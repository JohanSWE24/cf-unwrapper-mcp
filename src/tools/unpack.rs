use super::*;

pub(crate) fn unpack(s: &State, path: PathBuf) -> Result {
    let kind = kind(&path)?;
    if !path.is_file() {
        return Err(bad("expected regular file"));
    }
    let mut session = Session::create(&s.root, path, kind)?;
    let bytes = fs::read(&session.source)?;
    let mut count = 0;
    if !session.raw {
        let cfg = Config::open(&bytes).map_err(Error::Invalid)?;
        match xml::export(&cfg, &session.path()) {
            Ok(report)
                if report.errors.is_empty()
                    && (session.kind != "epf" || report.skipped.values().all(|n| *n == 0)) =>
            {
                count = report.files;
                session.skipped = report
                    .skipped
                    .iter()
                    .filter(|(_, n)| **n != 0)
                    .map(|(role, n)| format!("{role}: {n}"))
                    .collect();
            }
            Ok(report) if session.kind != "epf" => {
                return Err(Error::Invalid(report.errors.join("; ")))
            }
            Err(e) if session.kind != "epf" => return Err(Error::Invalid(e)),
            _ => {
                // Never combine an incomplete Designer export with the raw tree.
                fs::remove_dir_all(session.path())?;
                session.raw = true;
            }
        }
    }
    if session.raw {
        count =
            cf_unwrapper::unpack::unpack_file(&bytes, &session.path()).map_err(Error::Invalid)?;
    }
    let mut v = session.info();
    v["files"] = json!(count);
    s.add(session);
    Ok(v)
}
