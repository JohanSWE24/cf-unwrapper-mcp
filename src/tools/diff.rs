use super::*;
pub(crate) fn diff(s: &State, a: DiffArgs) -> Result {
    if a.dir_a == a.dir_b {
        return read(s, &a.dir_a, |_| Ok(json!({"changes":[]})));
    }
    read(s, &a.dir_a, |left| {
        read(s, &a.dir_b, |right| {
            let mut paths = BTreeSet::new();
            for d in [left, right] {
                for p in files(d)? {
                    paths.insert(rel(d, &p));
                }
            }
            let mut changes = vec![];
            let mut budget = 1024 * 1024usize;
            for key in paths {
                let x = left.join(&key);
                let y = right.join(&key);
                let mut item = json!({"path":key});
                item["change"] = if !x.exists() {
                    json!("added")
                } else if !y.exists() {
                    json!("deleted")
                } else {
                    let l = fs::read(&x)?;
                    let r = fs::read(&y)?;
                    if l == r {
                        continue;
                    }
                    if a.full.unwrap_or_default()
                        && search::searchable(&x)
                        && l.len() + r.len() <= budget
                    {
                        budget -= l.len() + r.len();
                        if let (Ok(l), Ok(r)) = (std::str::from_utf8(&l), std::str::from_utf8(&r)) {
                            item["patch"] = json!(similar::TextDiff::configure()
                                .timeout(std::time::Duration::from_secs(1))
                                .diff_lines(l, r)
                                .unified_diff()
                                .to_string());
                        }
                    }
                    json!("modified")
                };
                changes.push(item)
            }
            Ok(json!({"changes":changes}))
        })
    })
}
