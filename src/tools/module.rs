use super::*;
fn module_path(d: &Path, obj: &str, module: Option<&str>) -> Result<PathBuf> {
    if d.join(".cfkit").exists() {
        if !matches!(module, None | Some("text" | "module")) {
            return Err(bad("expected text"));
        }
        return files(d)?
            .into_iter()
            .find(|p| (p.ends_with("text") || p.ends_with("module")) && rel(d, p) == obj)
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
    let p = if obj.parent().is_some_and(|parent| parent.ends_with("Forms")) {
        if !matches!(m, "Module" | "FormModule") {
            return Err(bad("use Module for a form"));
        }
        let form = ext.join("Form");
        if form.is_symlink() {
            return Err(bad("link"));
        }
        let module = form.join("Module.bsl");
        if !module.is_file() {
            let bin = ext.join("Form.bin");
            if bin.is_file() && !bin.is_symlink() {
                return Ok(bin);
            }
            return Err(bad("form has no accessible BSL module"));
        }
        module
    } else {
        ext.join(format!("{m}.bsl"))
    };
    if p.is_symlink() {
        return Err(bad("link"));
    }
    Ok(p)
}
pub(crate) fn read_module(s: &State, a: ReadModuleArgs) -> Result {
    read(s, &a.dir_path, |d| {
        let p = module_path(d, &a.object_path, a.module_name.as_deref())?;
        let raw = source(&p)?;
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
        source(&p)?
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
    if p.ends_with("Form.bin") {
        let updated = embedded(&fs::read(&p)?, Some(v.as_bytes()), 0)?;
        save(&p, &updated, true)?;
    } else {
        save(&p, v.as_bytes(), true)?;
    }
    Ok(json!({"path":rel(&a.dir_path,&p),"bytes":v.len()}))
}

// Ordinary forms can wrap the module in another 1C container.
// Keep sibling entries, timestamps and container widths unchanged.
fn embedded(data: &[u8], replacement: Option<&[u8]>, depth: u8) -> Result<Vec<u8>> {
    if depth > 2 {
        return Err(bad("unsupported module nesting"));
    }
    let mut c = container::read_at(data, 0).map_err(|_| bad("invalid form container"))?;
    let entry = c
        .entries
        .iter_mut()
        .find(|e| e.name == "module" || e.name == "text")
        .ok_or_else(|| bad("form has no open module"))?;
    let bytes = if container::is_container(&entry.data) {
        embedded(&entry.data, replacement, depth + 1)?
    } else {
        if entry.data.len() > 16 * 1024 * 1024
            || entry.data.contains(&0)
            || std::str::from_utf8(&entry.data).is_err()
        {
            return Err(bad("unsupported module encoding"));
        }
        replacement.unwrap_or(&entry.data).to_vec()
    };
    if replacement.is_none() {
        return Ok(bytes);
    }
    entry.data = bytes;
    Ok(container::write_as(&c.entries, c.width))
}
pub(super) fn source(p: &Path) -> Result<String> {
    if p.ends_with("Form.bin") {
        String::from_utf8(embedded(&fs::read(p)?, None, 0)?).map_err(|_| bad("expected UTF-8"))
    } else {
        text(p)
    }
}
