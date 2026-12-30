use super::*;
pub(crate) fn unpack(s: &State, path: PathBuf) -> Result {
    let kind = kind(&path)?;
    if !path.is_file() {
        return Err(bad("expected regular file"));
    }
    let mut session = Session::create(&s.root, path, kind)?;
    if session.kind == "erf" {
        let count = cf_unwrapper::unpack::unpack_file(&fs::read(&session.source)?, &session.path())
            .map_err(Error::Invalid)?;
        let mut v = session.info();
        v["files"] = json!(count);
        s.add(session);
        return Ok(v);
    }
    let cfg = Config::open(&fs::read(&session.source)?).map_err(Error::Invalid)?;
    let report = xml::export(&cfg, &session.path()).map_err(Error::Invalid)?;
    if !report.errors.is_empty() {
        return Err(Error::Invalid(report.errors.join("; ")));
    }
    session.skipped = report
        .skipped
        .iter()
        .filter(|(_, n)| **n != 0)
        .map(|(role, n)| format!("{role}: {n}"))
        .collect();
    let mut v = session.info();
    v["files"] = json!(report.files);
    s.add(session);
    Ok(v)
}
