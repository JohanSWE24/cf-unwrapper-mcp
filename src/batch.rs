use crate::bsl::*;
use anyhow::{ensure, Result};
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    thread,
};

fn selected(path: &Path, include: &[String]) -> bool {
    if !supported(path) {
        return false;
    }
    if include.is_empty() {
        return true;
    }
    let s = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    include.iter().any(|part| s.contains(part))
}
fn allowed(path: &Path) -> bool {
    !path
        .components()
        .any(|c| c.as_os_str().to_string_lossy().to_lowercase() == "архив")
}
fn is_zip(p: &Path) -> bool {
    extension(p) == "zip"
        && !p
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .eq_ignore_ascii_case("settings.zip")
}
fn scan(
    path: &Path,
    opt: &Options,
    include: &[String],
    analyzer: Option<&Path>,
    send: &impl Fn(Value) -> Result<()>,
) -> Result<()> {
    if !is_zip(path) {
        return send(analyze(path, &load(path)?, opt, analyzer)?);
    }
    let mut archive = zip::ZipArchive::new(fs::File::open(path)?)?;
    let mut total = 0;
    for i in 0..archive.len() {
        let mut item = match archive.by_index(i) {
            Ok(item) => item,
            Err(e) => {
                send(json!({"archive":path,"index":i,"error":e.to_string()}))?;
                continue;
            }
        };
        let name = PathBuf::from(item.name().replace('\\', "/"));
        if item.is_dir() || !allowed(&name) || !selected(&name, include) {
            continue;
        }
        let result = (|| -> Result<Value> {
            ensure!(item.size() <= MAX, "Запись больше 512 МиБ");
            total += item.size();
            ensure!(
                total <= 4 * 1024 * 1024 * 1024u64,
                "Превышен лимит ZIP в 4 ГиБ"
            );
            let mut data = vec![];
            (&mut item).take(MAX + 1).read_to_end(&mut data)?;
            ensure!(
                data.len() as u64 == item.size(),
                "Некорректный размер записи"
            );
            analyze(&name, &data, opt, analyzer)
        })();
        let mut row = result.unwrap_or_else(|e| json!({"path":name,"error":e.to_string()}));
        row["archive"] = json!(path);
        send(row)?;
    }
    Ok(())
}
pub(crate) fn run(
    root: &Path,
    opt: &Options,
    include: &[String],
    jobs: usize,
    out: Option<&Path>,
    analyzer: Option<&Path>,
) -> Result<()> {
    ensure!((1..=16).contains(&jobs), "Число потоков от 1 до 16");
    ensure!(!root.is_symlink(), "Ссылки не поддерживаются");
    ensure!(
        include.iter().all(|s| !s.trim().is_empty()),
        "Укажите непустой фильтр --include"
    );
    let patterns: Vec<_> = include.iter().map(|s| s.to_lowercase()).collect();
    let include = patterns.as_slice();
    let base = root.canonicalize()?;
    let mut paths = Vec::new();
    let mut failures = 0;
    for e in walkdir::WalkDir::new(&base)
        .into_iter()
        .filter_entry(|e| !e.file_type().is_dir() || allowed(e.path()))
    {
        match e {
            Ok(e)
                if e.file_type().is_file() && (is_zip(e.path()) || selected(e.path(), include)) =>
            {
                paths.push(e.into_path())
            }
            Err(e) => {
                failures += 1;
                eprintln!("Ошибка обхода {e}");
            }
            _ => {}
        }
    }
    ensure!(!paths.is_empty(), "Нет подходящих файлов");
    let sink: Box<dyn Write + Send> = if let Some(p) = out {
        Box::new(fs::File::create_new(p)?)
    } else {
        Box::new(io::stdout())
    };
    let writer = Mutex::new((io::BufWriter::new(sink), 0usize, failures, 0u64));
    let emit = |row: Value| -> Result<()> {
        let mut w = writer.lock().unwrap();
        serde_json::to_writer(&mut w.0, &row)?;
        writeln!(w.0)?;
        w.1 += 1;
        w.2 += usize::from(row.get("error").is_some());
        w.3 += row["matched"].as_u64().unwrap_or(0);
        Ok(())
    };
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    thread::scope(|s| -> Result<()> {
        let handles: Vec<_> = (0..jobs.min(paths.len()))
            .map(|_| {
                s.spawn(|| -> Result<()> {
                    while let Some(p) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
                        if let Err(e) = scan(p, opt, include, analyzer, &emit) {
                            emit(json!({"path":p,"error":e.to_string()}))?;
                        }
                        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
                        if n.is_multiple_of(100) || n == paths.len() {
                            eprintln!("Обработано {n}/{}", paths.len());
                        }
                    }
                    Ok(())
                })
            })
            .collect();
        for h in handles {
            h.join().map_err(|_| anyhow::anyhow!("Ошибка потока"))??;
        }
        Ok(())
    })?;
    let (mut w, n, errors, hits) = writer.into_inner().unwrap();
    w.flush()?;
    eprintln!("Записей {n}, совпадений {hits}, ошибок {errors}");
    ensure!(n > 0 && errors == 0, "Проверьте результаты обработки");
    Ok(())
}
