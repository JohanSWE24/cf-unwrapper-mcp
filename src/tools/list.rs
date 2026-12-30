use super::*;
pub(crate) fn list_objects(s: &State, a: ListObjectsArgs) -> Result {
    read(s, &a.dir_path, |d| {
        if d.join(".cfkit").exists() {
            let mut raw = vec![];
            for p in files(d)? {
                if p.ends_with("text") || p.ends_with("module") {
                    raw.push(rel(d, &p))
                }
            }
            return Ok(json!({"objects":{"Raw":raw}}));
        }
        let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for p in files(d)? {
            if p.extension().is_none_or(|x| x != "xml") {
                continue;
            }
            let key = rel(d, &p.with_extension(""));
            if key
                .split('/')
                .any(|k| matches!(k, "Ext" | "Forms" | "Templates"))
                || key == "ConfigDumpInfo"
            {
                continue;
            }
            let group = key.split_once('/').map_or("Root", |(g, _)| g);
            groups.entry(group.into()).or_default().push(key);
        }
        Ok(json!({"objects":groups}))
    })
}
