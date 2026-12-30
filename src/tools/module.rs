use super::*;
fn module_path(d: &Path, obj: &str, module: Option<&str>) -> Result<PathBuf> {
    if d.join(".cfkit").exists() {
        if !matches!(module, None | Some("text")) {
            return Err(bad("expected text"));
        }
        return files(d)?
            .into_iter()
            .find(|p| p.ends_with("text") && rel(d, p) == obj)
            .ok_or_else(|| bad("unknown raw module"));
    }
    let obj = object(d, obj)?;
    let ext = if obj == d.join("Configuration") {
        d.join("Ext")
    } else {
        obj.join("Ext")
    };
    if ext.is_symlink() {
        return Err(bad("link"));
    }
    let m = match module {
        Some(m) => name(m.strip_suffix(".bsl").unwrap_or(m))?,
        None if ext.join("ObjectModule.bsl").is_file() => "ObjectModule",
        None => "Module",
    };
    let p = ext.join(format!("{m}.bsl"));
    if p.is_symlink() {
        return Err(bad("link"));
    }
    Ok(p)
}
pub(crate) fn read_module(s: &State, a: ReadModuleArgs) -> Result {
    read(s, &a.dir_path, |d| {
        let p = module_path(d, &a.object_path, a.module_name.as_deref())?;
        let raw = text(&p)?;
        let v = raw.trim_start_matches('\u{feff}');
        let content = if let Some(ranges) = a.ranges {
            let lines: Vec<_> = v.lines().collect();
            let mut out = String::new();
            for [l, h] in ranges {
                if l == 0 || h < l || h > lines.len() {
                    return Err(bad("invalid line range"));
                }
                if !out.is_empty() {
                    out.push('\n')
                }
                out.push_str(&lines[l - 1..h].join("\n"));
                if out.len() > 16 * 1024 * 1024 {
                    return Err(bad("range limit"));
                }
            }
            out
        } else {
            v.to_owned()
        };
        Ok(json!({"path":rel(d,&p),"content":content}))
    })
}
pub(crate) fn write_module(s: &State, a: WriteModuleArgs) -> Result {
    let session = s.get(&a.dir_path)?;
    let _lock = session.gate.write().map_err(|_| bad("session failed"))?;
    let p = module_path(&a.dir_path, &a.object_path, Some(&a.module_name))?;
    let old = if p.exists() {
        text(&p)?
    } else if p.file_name().is_some_and(|n| n == "ObjectModule.bsl") {
        fs::create_dir_all(p.parent().ok_or_else(|| bad("invalid path"))?)?;
        "\u{feff}\r\n".into()
    } else {
        return Err(bad("unknown module"));
    };
    let mut v = a
        .content
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n");
    if old.contains("\r\n") {
        v = v.replace('\n', "\r\n")
    }
    if old.starts_with('\u{feff}') {
        v.insert(0, '\u{feff}')
    }
    if v.len() > 16 * 1024 * 1024 {
        return Err(bad("module too large"));
    }
    save(&p, v.as_bytes(), true)?;
    Ok(json!({"path":rel(&a.dir_path,&p),"bytes":v.len()}))
}
