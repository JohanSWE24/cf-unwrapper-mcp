use super::*;
pub(crate) fn repack(s: &State, a: RepackArgs) -> Result {
    let session = s.get(&a.dir_path)?;
    let _lock = session.gate.read().map_err(|_| bad("session failed"))?;
    if kind(&a.output_path)? != session.kind || a.output_path.exists() {
        return Err(bad("choose a new path with the original extension"));
    }
    if a.output_path
        .parent()
        .ok_or_else(|| bad("missing parent"))?
        .canonicalize()?
        .starts_with(s.root.canonicalize()?)
    {
        return Err(bad("output inside session"));
    }
    if !session.skipped.is_empty() {
        return Err(bad("export skipped entries"));
    }
    let d = session.path();
    let paths = files(&d)?;
    let data = if session.raw {
        cf_unwrapper::unpack::pack_dir(&d).map_err(Error::Invalid)?
    } else {
        let input = if session.kind == "epf" {
            paths
                .into_iter()
                .find(|p| {
                    p.parent() == Some(d.as_path())
                        && p.extension().is_some_and(|v| v == "xml")
                        && !p.ends_with("ConfigDumpInfo.xml")
                })
                .ok_or_else(|| bad("missing external XML"))?
        } else {
            d
        };
        let imp = xml::imp::import(&input, None).map_err(Error::Invalid)?;
        if !imp.refused.is_empty() {
            return Err(Error::Invalid(format!("refused: {:?}", imp.refused)));
        }
        xml::imp::cf(&input, &imp).map_err(Error::Invalid)?
    };
    if session.kind != "erf" {
        Config::open(&data).map_err(Error::Invalid)?;
    }
    let mut v = info::check(&data)?;
    save(&a.output_path, &data, false)?;
    v["output_path"] = json!(a.output_path);
    Ok(v)
}
