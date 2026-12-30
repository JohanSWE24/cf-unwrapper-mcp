use super::*;
pub(super) fn searchable(p: &Path) -> bool {
    p.ends_with("text")
        || p.ends_with("module")
        || matches!(p.extension().and_then(|v| v.to_str()), Some("xml" | "bsl"))
}
pub(crate) fn search(s: &State, a: SearchArgs) -> Result {
    read(s, &a.dir_path, |d| {
        if a.query.is_empty() {
            return Err(bad("empty query"));
        }
        let normalize = |v: &str| {
            if a.case_sensitive.unwrap_or(false) {
                v.to_owned()
            } else {
                v.to_lowercase()
            }
        };
        let query = normalize(&a.query);
        let mut hits = vec![];
        let mut skipped = 0;
        for p in files(d)?
            .into_iter()
            .filter(|p| searchable(p) || p.ends_with("Form.bin"))
        {
            let Ok(v) = module::source(&p) else {
                skipped += 1;
                continue;
            };
            for (i, line) in v.lines().enumerate() {
                if normalize(line).contains(&query) {
                    if hits.len() == 500 {
                        return Ok(json!({"hits":hits,"truncated":true,"skipped":skipped}));
                    }
                    hits.push(json!({"file":rel(d,&p),"line":i+1,"text":line.chars().take(500).collect::<String>()}))
                }
            }
        }
        Ok(json!({"hits":hits,"truncated":false,"skipped":skipped}))
    })
}
