use crate::error::{bad, Result};
use std::path::{Path, PathBuf};
pub fn kind(p: &Path) -> Result<String> {
    if !p.is_absolute()
        || p.components().any(|c| c == std::path::Component::ParentDir)
        || p.is_symlink()
    {
        return Err(bad("expected absolute non-link path"));
    }
    let ext = p
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "cf" | "cfe" | "epf" | "erf") {
        return Err(bad("unsupported extension"));
    }
    Ok(ext)
}
pub fn name(s: &str) -> Result<&str> {
    if s.is_empty() || !s.chars().all(|c| c == '_' || c.is_alphanumeric()) {
        return Err(bad("invalid identifier"));
    }
    Ok(s)
}
pub fn object(dir: &Path, s: &str) -> Result<PathBuf> {
    let s = s.strip_suffix(".xml").unwrap_or(s);
    let mut p = dir.to_owned();
    for part in s.split('/') {
        p.push(name(part)?);
        if p.is_symlink() {
            return Err(bad("link"));
        }
    }
    let xml = p.with_extension("xml");
    if !xml.is_file() || xml.is_symlink() {
        return Err(bad("unknown object"));
    }
    Ok(p)
}
