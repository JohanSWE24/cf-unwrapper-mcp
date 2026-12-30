//! Read original container metadata directly, including managed forms, without XML export.
use anyhow::{ensure, Context, Result};
use cf_unwrapper::meta::Config;
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

pub(crate) const MAX: u64 = 512 * 1024 * 1024;
pub(crate) fn extension(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
pub(crate) fn supported(p: &Path) -> bool {
    matches!(extension(p).as_str(), "epf" | "cf" | "cfe" | "bsl")
}
pub(crate) fn load(p: &Path) -> Result<Vec<u8>> {
    let meta = p.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= MAX,
        "Нужен обычный файл до 512 МиБ"
    );
    Ok(fs::read(p)?)
}
#[derive(Default)]
pub(crate) struct Options {
    pub name: Option<String>,
    pub exports: bool,
    pub modules_only: bool,
    pub source: bool,
}
fn parse(parser: &mut tree_sitter::Parser, src: &str, opt: &Options) -> Result<Value> {
    let tree = parser
        .parse(src, None)
        .context("Не удалось разобрать BSL")?;
    let mut cursor = tree.walk();
    let mut methods = Vec::new();
    let mut errors = Vec::new();
    let mut count = 0;
    let query = opt.name.as_deref().unwrap_or_default().to_lowercase();
    loop {
        let n = cursor.node();
        if n.is_error() || n.is_missing() {
            count += 1;
            if errors.len() < 50 {
                errors.push(json!({"line":n.start_position().row+1,"kind":n.kind(),"missing":n.is_missing()}));
            }
        }
        let kind = match n.kind() {
            "procedure_definition" => Some("Процедура"),
            "function_definition" => Some("Функция"),
            _ => None,
        };
        if let (Some(kind), Some(id)) = (kind, n.child_by_field_name("name")) {
            let name = &src[id.byte_range()];
            let export = n.child_by_field_name("export").is_some();
            if (!opt.exports || export) && name.to_lowercase().contains(&query) {
                let mut params = Vec::new();
                if let Some(args) = n.child_by_field_name("parameters") {
                    let mut w = args.walk();
                    for arg in args.named_children(&mut w) {
                        if let Some(key) = arg.child_by_field_name("name") {
                            params.push(&src[key.byte_range()]);
                        }
                    }
                }
                let mut method = json!({"name":name,"kind":kind,"export":export,"parameters":params,"line":n.start_position().row+1,"end_line":n.end_position().row+1});
                if opt.source {
                    method["source"] = json!(&src[n.byte_range()]);
                }
                methods.push(method);
            }
        }

        // Skip clean method bodies, but follow regions and preprocessor branches.
        if (kind.is_none() || n.has_error()) && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return Ok(json!({"methods":methods,"parse_errors":count,"errors":errors}));
            }
        }
    }
}

pub(crate) fn analyze(
    path: &Path,
    bytes: &[u8],
    opt: &Options,
    analyzer: Option<&Path>,
) -> Result<Value> {
    ensure!(supported(path), "Поддерживаются EPF, CF, CFE и BSL");
    ensure!(
        !opt.source || opt.name.as_deref().is_some_and(|s| !s.trim().is_empty()),
        "Для выдачи кода укажите непустое имя"
    );
    ensure!(
        !opt.modules_only || !(opt.exports || opt.name.is_some()),
        "Режим списка модулей несовместим с фильтрами"
    );
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_bsl::LANGUAGE.into())?;
    let temp = analyzer.map(|_| tempfile::tempdir()).transpose()?;
    let mut modules = vec![];
    let mut skipped = vec![];
    let mut found = 0;
    let mut issues = 0;
    let mut visit = |entry: String, label: String, source: Option<String>| -> Result<()> {
        let Some(text) = source.filter(|s| !s.contains('\0') && !s.contains('\u{fffd}')) else {
            skipped.push(entry);
            return Ok(());
        };
        let src = text.trim_start_matches('\u{feff}');
        let mut row = if opt.modules_only {
            json!({})
        } else {
            parse(&mut parser, src, opt)?
        };
        found += row["methods"].as_array().map_or(0, Vec::len);
        issues += row["parse_errors"].as_u64().unwrap_or(0);
        row["entry"] = json!(entry);
        row["module"] = json!(label);
        row["lines"] = json!(src.lines().count());
        if let Some(dir) = &temp {
            let file = format!("Module_{}.bsl", modules.len());
            fs::write(dir.path().join(&file), src)?;
            row["file"] = json!(file);
        }
        modules.push(row);
        Ok(())
    };
    if extension(path) == "bsl" {
        visit(
            String::from("BSL"),
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            Some(std::str::from_utf8(bytes)?.to_owned()),
        )?;
    } else {
        let cfg = Config::open(bytes).map_err(anyhow::Error::msg)?;
        for (entry, label) in cfg.module_entries() {
            let src = cfg.module_text(&entry);
            visit(entry, label, src)?;
        }
    }
    let mut report = json!({"path":path,"module_count":modules.len(),"matched":found,"parse_errors":issues,"skipped":skipped});
    report["modules"] = Value::Array(modules);
    if let (Some(exe), Some(dir)) = (analyzer, temp) {
        ensure!(report["module_count"] != 0, "Нет доступных модулей");
        let binary = exe
            .canonicalize()
            .context("Укажите путь к bsl-analyzer-app")?;
        let output = Command::new(binary)
            .current_dir(dir.path())
            .args(["analyze", "-s", ".", "--format=jsonl"])
            .output()?;
        ensure!(
            output.status.success(),
            "BSL Analyzer завершился с кодом {}",
            output.status
        );
        let mut done = false;
        for line in std::str::from_utf8(&output.stdout)?
            .lines()
            .filter(|s| !s.trim().is_empty())
        {
            let event: Value = serde_json::from_str(line)?;
            match event["type"].as_str() {
                Some("file") => {
                    let f = Path::new(event["path"].as_str().context("Нет пути BSL")?)
                        .file_name()
                        .and_then(|v| v.to_str())
                        .context("Нет имени BSL")?;
                    let row = report["modules"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|m| m["file"] == f)
                        .context("Неизвестный модуль")?;
                    row["diagnostics"] = event["diagnostics"].clone();
                }
                Some("start") => report["analyzer_version"] = event["version"].clone(),
                Some("done") => {
                    done = true;
                    report["analyzer"] = event;
                }
                _ => {}
            }
        }
        ensure!(done, "Неполный ответ BSL Analyzer");
    }
    if opt.name.is_some() && analyzer.is_none() {
        if let Some(rows) = report["modules"].as_array_mut() {
            rows.retain(|row| row["methods"].as_array().is_some_and(|v| !v.is_empty()));
        }
    }
    Ok(report)
}
