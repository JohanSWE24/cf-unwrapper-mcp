use super::*;
pub(crate) fn info(s: &State, a: InfoArgs) -> Result {
    if let Ok(session) = s.get(&a.path) {
        return Ok(session.info());
    }
    let ext = kind(&a.path)?;
    if !a.path.is_file() {
        return Err(bad("file or active session required"));
    }
    Ok(json!({"path":a.path,"kind":ext,"bytes":a.path.metadata()?.len()}))
}
pub(super) fn check(data: &[u8]) -> Result {
    let parts = container::read_all(data).map_err(|e| Error::Invalid(e.to_string()))?;
    if parts.is_empty() {
        return Err(bad("empty container"));
    }

    Ok(json!({"parts":parts.len(),"bytes":data.len()}))
}
pub(crate) fn verify(_: &State, a: VerifyArgs) -> Result {
    let ext = kind(&a.file_path)?;
    if !a.file_path.is_file() {
        return Err(bad("file required"));
    }
    let data = fs::read(&a.file_path)?;
    if ext != "erf" {
        Config::open(&data).map_err(Error::Invalid)?;
    }
    check(&data)
}
