use crate::error::{bad, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub fn files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = vec![];
    for e in walkdir::WalkDir::new(root)
        .follow_root_links(false)
        .sort_by_file_name()
    {
        let e = e?;
        if e.file_type().is_symlink() {
            return Err(bad("links forbidden"));
        }
        if e.file_type().is_file() {
            out.push(e.into_path())
        }
    }
    Ok(out)
}
pub fn text(p: &Path) -> Result<String> {
    if p.metadata()?.len() > 16 * 1024 * 1024 {
        return Err(bad("text exceeds 16 MiB"));
    }
    Ok(fs::read_to_string(p)?)
}
pub fn save(path: &Path, data: &[u8], replace: bool) -> Result<()> {
    let mut tmp =
        tempfile::NamedTempFile::new_in(path.parent().ok_or_else(|| bad("missing parent"))?)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    if replace {
        tmp.persist(path)
    } else {
        tmp.persist_noclobber(path)
    }
    .map_err(|e| e.error)?;
    Ok(())
}
