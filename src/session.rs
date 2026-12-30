use crate::error::{bad, Result};
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, RwLock},
    time::Duration,
};
use tempfile::TempDir;
use tokio::sync::Semaphore;
use uuid::Uuid;

pub struct Session {
    pub id: String,
    pub source: PathBuf,
    pub kind: String,
    pub raw: bool,
    pub bytes: u64,
    pub created: DateTime<Utc>,
    pub gate: RwLock<()>,
    pub skipped: Vec<String>,
    lease: File,
    dir: TempDir,
}
impl Session {
    pub fn create(root: &Path, source: PathBuf, kind: String) -> Result<Self> {
        let id = Uuid::new_v4().to_string();
        let dir = tempfile::Builder::new()
            .prefix(&format!("cfmcp-{id}-"))
            .tempdir_in(root)?;
        let lease = File::create_new(dir.path().join(".lease"))?;
        fs2::FileExt::try_lock_exclusive(&lease)?;
        fs::create_dir(dir.path().join("xml"))?;
        Ok(Self {
            id,
            bytes: source.metadata()?.len(),
            source,
            raw: kind == "erf",
            kind,
            created: Utc::now(),
            gate: RwLock::new(()),
            skipped: vec![],
            lease,
            dir,
        })
    }
    pub fn path(&self) -> PathBuf {
        self.dir.path().join("xml")
    }
    pub fn info(&self) -> Value {
        json!({"id":self.id,"source_file":self.source,"dir_path":self.path(),"kind":self.kind,"created_at":self.created,"bytes":self.bytes,"fallback":self.raw && self.kind=="epf","format":if self.raw{"raw"}else{"xml"},"skipped":self.skipped})
    }
    fn close(self) -> Result<()> {
        drop(self.lease);
        self.dir.close()?;
        Ok(())
    }
}

#[derive(Default)]
struct Registry {
    dirs: BTreeMap<PathBuf, Arc<Session>>,
    jobs: BTreeMap<String, Value>,
}
pub struct State {
    pub root: PathBuf,
    reg: Mutex<Registry>,
    pub pool: Arc<Semaphore>,
}
impl State {
    pub fn new() -> anyhow::Result<Self> {
        let base = env::var_os("CF_UNWRAPPER_MCP_TEMP_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        anyhow::ensure!(base.is_absolute(), "temporary path must be absolute");
        let root = base.join("cf-unwrapper-mcp");
        fs::create_dir_all(&root)?;
        anyhow::ensure!(!root.is_symlink(), "invalid temporary root");
        if let Ok(hours) = env::var("CF_UNWRAPPER_MCP_MAX_AGE_HOURS") {
            let age = Duration::from_secs(hours.parse::<u64>()?.saturating_mul(3600));
            for e in fs::read_dir(&root)? {
                let e = e?;
                let p = e.path();
                let marker = p.join(".lease");
                if !e.file_type()?.is_dir()
                    || !e.file_name().to_string_lossy().starts_with("cfmcp-")
                    || marker.is_symlink()
                {
                    continue;
                }
                if let Ok(f) = File::options().read(true).write(true).open(marker) {
                    if f.metadata()?.modified()?.elapsed().is_ok_and(|t| t > age)
                        && fs2::FileExt::try_lock_exclusive(&f).is_ok()
                    {
                        if let Err(e) = fs::remove_dir_all(&p) {
                            tracing::warn!("{e}")
                        }
                    }
                }
            }
        }
        Ok(Self {
            root,
            reg: Mutex::default(),
            pool: Arc::new(Semaphore::new(2)),
        })
    }
    fn registry(&self) -> std::sync::MutexGuard<'_, Registry> {
        self.reg.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn add(&self, s: Session) {
        self.registry().dirs.insert(s.path(), Arc::new(s));
    }
    pub fn get(&self, p: &Path) -> Result<Arc<Session>> {
        self.registry()
            .dirs
            .get(p)
            .filter(|s| !s.dir.path().is_symlink() && !s.path().is_symlink() && s.path().is_dir())
            .cloned()
            .ok_or_else(|| bad("unknown session"))
    }
    pub fn clean(&self, path: Option<PathBuf>, all: bool) -> Result {
        if path.is_some() == all {
            return Err(bad("supply dir_path or all=true"));
        }
        let mut r = self.registry();
        if all && r.jobs.values().any(|v| v["state"] == "running") {
            return Err(bad("jobs running"));
        }
        let paths = path
            .map(|p| vec![p])
            .unwrap_or_else(|| r.dirs.keys().cloned().collect());
        for p in &paths {
            if Arc::strong_count(r.dirs.get(p).ok_or_else(|| bad("unknown session"))?) != 1 {
                return Err(bad("session busy"));
            }
        }
        let removed: Vec<_> = paths.iter().filter_map(|p| r.dirs.remove(p)).collect();
        drop(r);
        for s in removed {
            Arc::try_unwrap(s).map_err(|_| bad("busy"))?.close()?
        }
        Ok(json!({"deleted":paths.len()}))
    }
    pub fn reserve(&self) -> Result<String> {
        let mut r = self.registry();
        if r.jobs.values().filter(|v| v["state"] == "running").count() >= 8 {
            return Err(bad("queue full"));
        }
        if r.jobs.len() >= 128 {
            if let Some(id) = r
                .jobs
                .iter()
                .find(|(_, v)| v["state"] != "running")
                .map(|(k, _)| k.clone())
            {
                r.jobs.remove(&id);
            }
        }
        let id = Uuid::new_v4().to_string();
        r.jobs.insert(id.clone(), json!({"state":"running"}));
        Ok(id)
    }
    pub fn finish(&self, id: String, v: Value) {
        self.registry().jobs.insert(id, v);
    }
    pub fn status(&self, id: &str) -> Result {
        self.registry()
            .jobs
            .get(id)
            .cloned()
            .ok_or_else(|| bad("unknown job"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleanup_respects_ownership() {
        let tmp = tempfile::tempdir().unwrap();
        let s = State {
            root: tmp.path().into(),
            reg: Mutex::default(),
            pool: Arc::new(Semaphore::new(1)),
        };
        let session = Session::create(&s.root, "Cargo.toml".into(), "cf".into()).unwrap();
        let d = session.path();
        s.add(session);
        let held = s.get(&d).unwrap();
        assert!(s.clean(None, true).is_err());
        assert!(s.clean(None, false).is_err());
        assert!(s.clean(Some(tmp.path().into()), false).is_err());
        drop(held);
        s.clean(Some(d.clone()), false).unwrap();
        assert!(!d.exists());
        assert!(s.get(&d).is_err());
    }
    #[test]
    fn jobs_are_bounded() {
        let s = State::new().unwrap();
        let ids: Vec<_> = (0..8).map(|_| s.reserve().unwrap()).collect();
        assert!(s.reserve().is_err());
        s.finish(ids[0].clone(), json!({"state":"done"}));
        assert!(s.reserve().is_ok());
    }
}
