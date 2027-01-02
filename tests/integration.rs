use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdout, Command, Stdio},
};
struct Client {
    child: Child,
    reader: BufReader<ChildStdout>,
}
impl Drop for Client {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}
impl Client {
    fn new(tmp: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cf-unwrapper-mcp"))
            .env("CF_UNWRAPPER_MCP_TEMP_DIR", tmp)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let reader = BufReader::new(child.stdout.take().unwrap());
        let mut c = Self { child, reader };
        c.rpc("initialize",json!({"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}));
        writeln!(
            c.child.stdin.as_mut().unwrap(),
            "{}",
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .unwrap();
        c
    }
    fn rpc(&mut self, m: &str, a: Value) -> Value {
        writeln!(
            self.child.stdin.as_mut().unwrap(),
            "{}",
            json!({"jsonrpc":"2.0","method":m,"id":1,"params":a})
        )
        .unwrap();
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        assert!(v.get("result").is_some(), "{v}");
        v["result"].clone()
    }
    fn call(&mut self, n: &str, a: Value) -> Value {
        let r = self.rpc("tools/call", json!({"name":n,"arguments":a}));
        let v = &r["structuredContent"];
        assert_eq!(r["isError"] == true, v["status"] == "error", "{r}");
        v.clone()
    }
    fn ok(&mut self, n: &str, a: Value) -> Value {
        let v = self.call(n, a);
        assert_eq!(v["status"], "ok", "{n}: {v}");
        v
    }
}
fn fixture() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/Module.epf")
}
#[test]
fn edit_reopen_cleanup() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let mut c = Client::new(tmp.path());
    assert_eq!(
        c.rpc("tools/list", json!({}))["tools"]
            .as_array()
            .unwrap()
            .len(),
        16
    );
    let f = fixture();
    let orig = std::fs::read(&f).unwrap();
    let d = c.ok("unpack", json!({"file_path":f}))["dir_path"].clone();
    let obj = json!({"dir_path":d,"object_path":"Demo"});
    assert_eq!(
        c.ok("list_objects", json!({"dir_path":d}))["objects"]["Root"][0],
        "Demo"
    );
    c.ok("info", json!({"path":d}));
    c.ok("verify", json!({"file_path":f}));
    assert!(c.ok("get_metadata", obj.clone())["xml"]
        .as_str()
        .unwrap()
        .contains("Demo"));
    assert_eq!(c.ok("list_forms", obj.clone())["forms"], json!([]));
    assert_eq!(
        c.call(
            "read_form",
            json!({"dir_path":d,"object_path":"Demo","form_name":"Missing"})
        )["status"],
        "error"
    );
    assert!(c.ok("read_module", obj.clone())["content"]
        .as_str()
        .unwrap()
        .contains("Тест"));
    let code = "Процедура Новая() Экспорт\r\nКонецПроцедуры\r\n";
    c.ok(
        "write_module",
        json!({"dir_path":d,"object_path":"Demo","module_name":"ObjectModule","content":code}),
    );
    assert_eq!(
        c.ok("search", json!({"dir_path":d,"query":"новая"}))["hits"][0]["line"],
        1
    );
    let out = tmp.path().join("Новая.epf");
    c.ok("repack", json!({"dir_path":d,"output_path":out}));
    assert_eq!(
        c.call("repack", json!({"dir_path":d,"output_path":out}))["status"],
        "error"
    );
    let e = c.ok("unpack", json!({"file_path":out}))["dir_path"].clone();
    assert_ne!(e, d);
    assert_eq!(
        c.ok("read_module", json!({"dir_path":e,"object_path":"Demo"}))["content"],
        code
    );
    assert_eq!(
        c.ok(
            "read_module",
            json!({"dir_path":e,"object_path":"Demo","ranges":[[2,2]]})
        )["content"],
        "КонецПроцедуры"
    );
    c.ok("diff", json!({"dir_a":d,"dir_b":e,"full":true}));
    assert_eq!(std::fs::read(f).unwrap(), orig);
    c.ok("cleanup", json!({"dir_path":d}));
    assert!(!Path::new(d.as_str().unwrap()).exists());
    c.ok("cleanup", json!({"all":true}));
}
#[test]
fn async_and_invalid_paths() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let mut c = Client::new(tmp.path());
    let job = c.ok("unpack_async", json!({"file_path":fixture()}));
    let mut v = Value::Null;
    for _ in 0..200 {
        v = c.ok("job_status", json!({"job_id":job["job_id"]}));
        if v["state"] != "running" {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20))
    }
    assert_eq!(v["state"], "done", "{v}");
    let d = &v["result"]["dir_path"];
    assert_eq!(
        c.call(
            "get_metadata",
            json!({"dir_path":d,"object_path":"../Demo"})
        )["status"],
        "error"
    );
    assert_eq!(
        c.call("cleanup", json!({"dir_path":tmp.path()}))["status"],
        "error"
    );
    assert_eq!(
        c.call("unpack", json!({"file_path":"relative.epf"}))["status"],
        "error"
    );
    let bad = tmp.path().join("bad.cf");
    std::fs::write(&bad, b"bad").unwrap();
    assert_eq!(
        c.call("verify", json!({"file_path":bad}))["status"],
        "error"
    );
    c.ok("cleanup", json!({"all":true}));
}
#[test]
fn config_and_extension() {
    for (dir, kind) in [("", "cf"), ("extension", "cfe")] {
        let tmp = assert_fs::TempDir::new().unwrap();
        let mut c = Client::new(tmp.path());
        let root = tmp.path().join("src");
        std::fs::create_dir(&root).unwrap();
        let base = Path::new("tests/fixtures/upstream").join(dir);
        for e in walkdir::WalkDir::new(&base) {
            let e = e.unwrap();
            let p = e.path();
            if p.extension().is_some_and(|x| x == "xml")
                && (kind == "cfe" || p.parent() == Some(&base))
            {
                let dest = root.join(p.strip_prefix(&base).unwrap());
                std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
                std::fs::copy(p, dest).unwrap();
            }
        }
        let imp = cf_unwrapper::xml::imp::import(&root, None).unwrap();
        let f = tmp.path().join(format!("in.{kind}"));
        std::fs::write(&f, cf_unwrapper::xml::imp::cf(&root, &imp).unwrap()).unwrap();
        let session = c.ok("unpack", json!({"file_path":f}));
        let out = tmp.path().join(format!("out.{kind}"));
        c.ok(
            "repack",
            json!({"dir_path":session["dir_path"],"output_path":out}),
        );
        c.ok("verify", json!({"file_path":out}));
    }
}
#[test]
fn raw_mode_preserves_nested_text() {
    // This is a container-level test. The renamed EPF is not a real report.
    let tmp = assert_fs::TempDir::new().unwrap();
    let mut c = Client::new(tmp.path());
    let input = tmp.path().join("input.erf");
    std::fs::copy(fixture(), &input).unwrap();
    let d = c.ok("unpack", json!({"file_path":input}))["dir_path"].clone();
    let modules = c.ok("list_objects", json!({"dir_path":d}));
    let key = &modules["objects"]["Raw"][0];
    assert!(key.is_string(), "{modules}");
    c.ok(
        "write_module",
        json!({"dir_path":d,"object_path":key,"module_name":"text","content":"// updated"}),
    );
    let out = tmp.path().join("updated.erf");
    c.ok("repack", json!({"dir_path":d,"output_path":out}));
    let e = c.ok("unpack", json!({"file_path":out}))["dir_path"].clone();
    assert_eq!(
        c.ok("read_module", json!({"dir_path":e,"object_path":key}))["content"],
        "// updated"
    );
}
#[test]
fn managed_form_and_diff() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let mut c = Client::new(tmp.path());
    let a = c.ok("unpack", json!({"file_path":fixture()}))["dir_path"].clone();
    let b = c.ok("unpack", json!({"file_path":fixture()}))["dir_path"].clone();
    let forms = Path::new(a.as_str().unwrap()).join("Demo/Forms");
    std::fs::create_dir_all(forms.join("Main/Ext")).unwrap();
    std::fs::write(forms.join("Main.xml"), "<Descriptor/>").unwrap();
    std::fs::write(forms.join("Main/Ext/Form.xml"), "<Form/>").unwrap();
    assert_eq!(
        c.ok("list_forms", json!({"dir_path":a,"object_path":"Demo"}))["forms"][0],
        "Main"
    );
    assert_eq!(
        c.ok(
            "read_form",
            json!({"dir_path":a,"object_path":"Demo","form_name":"Main"})
        )["xml"],
        "<Form/>"
    );
    c.ok(
        "write_module",
        json!({"dir_path":b,"object_path":"Demo","module_name":"ObjectModule","content":"// edit"}),
    );
    let v = c.ok("diff", json!({"dir_a":a,"dir_b":b,"full":true}));
    assert!(v["changes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["patch"].as_str().is_some_and(|s| s
            .lines()
            .any(|line| line.starts_with('+') && line.ends_with("// edit")))));
    #[cfg(unix)]
    {
        let outside = tmp.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        std::os::unix::fs::symlink(outside, forms.join("Linked")).unwrap();
        assert_eq!(
            c.call("list_forms", json!({"dir_path":a,"object_path":"Demo"}))["status"],
            "error"
        );
    }
}

#[test]
fn managed_and_binary_form_modules() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let mut c = Client::new(tmp.path());
    let d = c.ok("unpack", json!({"file_path":fixture()}))["dir_path"].clone();
    let forms = Path::new(d.as_str().unwrap()).join("Demo/Forms");
    let ext = forms.join("Main/Ext");
    std::fs::create_dir_all(ext.join("Form")).unwrap();
    std::fs::write(forms.join("Main.xml"), "<Descriptor/>").unwrap();
    let bsl = ext.join("Form/Module.bsl");
    std::fs::write(&bsl, "\u{feff}// test").unwrap();
    let args = json!({"dir_path":d,"object_path":"Demo/Forms/Main"});
    assert_eq!(c.ok("read_module", args.clone())["content"], "// test");
    let write = json!({"dir_path":d,"object_path":"Demo/Forms/Main","module_name":"Module","content":"// Проверка"});
    c.ok("write_module", write.clone());
    assert_eq!(
        std::fs::read_to_string(&bsl).unwrap(),
        "\u{feff}// Проверка"
    );
    std::fs::remove_file(bsl).unwrap();
    use cf_unwrapper::container::{read_at, write as encode, Entry};
    let entry = |name: &str, data: Vec<u8>| Entry {
        name: name.into(),
        created: 1,
        modified: 2,
        data,
    };
    let inner = encode(&[entry("text", b"// inner".to_vec())]);
    let bin = ext.join("Form.bin");
    std::fs::write(
        &bin,
        encode(&[entry("module", inner), entry("form", vec![42])]),
    )
    .unwrap();
    assert_eq!(c.ok("read_module", args.clone())["content"], "// inner");
    c.ok("write_module", write);
    assert_eq!(c.ok("read_module", args)["content"], "// Проверка");
    let result = c.ok("search", json!({"dir_path":d,"query":"Проверка"}));
    assert_eq!(result["hits"][0]["file"], "Demo/Forms/Main/Ext/Form.bin");
    let bytes = std::fs::read(bin).unwrap();
    assert_eq!(read_at(&bytes, 0).unwrap().entries[1].data, vec![42]);
}

#[test]
fn shell_commands() {
    let run = |cmd: &str, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cf-unwrapper-mcp"))
            .arg(cmd)
            .arg("tests/fixtures/Module.epf")
            .args(args)
            .output()
            .unwrap()
    };
    for (cmd, args, key) in [
        ("verify", vec![], "parts"),
        ("list", vec![], "objects"),
        ("forms", vec!["Demo"], "forms"),
        ("search", vec!["Тест"], "hits"),
    ] {
        let out = run(cmd, &args);
        assert!(out.status.success(), "{:?}", out.stderr);
        let value: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert!(value.get(key).is_some());
        if cmd == "search" {
            assert!(!value[key].as_array().unwrap().is_empty());
        }
    }
    let out = run("read", &["Demo"]);
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("Тест"));
    let bad = run("read", &["NoSuchObject"]);
    assert!(!bad.status.success() && bad.stdout.is_empty());
}

#[test]
fn analyze_source_and_mcp() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let mut c = Client::new(tmp.path());
    let report = c.ok("analyze_bsl", json!({"file_path":fixture(),"exports":true}));
    assert_eq!(report["modules"][0]["methods"][0]["name"], "Тест");
    assert_eq!(
        c.call("analyze_bsl", json!({"file_path":"relative.epf"}))["status"],
        "error"
    );
    let file = tmp.path().join("Модуль.bsl");
    std::fs::write(&file,"// Процедура Ложная()\nПроцедура Настоящая(Знач А,\n Б = 0) Экспорт\n С = \"Функция Ложная()\";\nКонецПроцедуры\nFunction Test()\n Return 1;\nEndFunction").unwrap();
    let report = c.ok("analyze_bsl", json!({"file_path":file}));
    assert_eq!(report["matched"], 2);
    let method = &report["modules"][0]["methods"][0];
    assert_eq!(method["line"], 2);
    assert_eq!(method["parameters"], json!(["А", "Б"]));
    assert_eq!(method["export"], true);
    assert_eq!(
        c.ok("analyze_bsl", json!({"file_path":file,"name":"НАСТОЯЩ"}))["matched"],
        1
    );
    std::fs::write(&file, "Процедура Ошибка(\n").unwrap();
    assert!(
        c.ok("analyze_bsl", json!({"file_path":file}))["parse_errors"]
            .as_u64()
            .unwrap()
            > 0
    );
}
#[test]
fn batch_zip_filter_and_errors() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let root = tmp.path();
    let mut z = zip::ZipWriter::new(std::fs::File::create(root.join("пример.zip")).unwrap());
    for name in ["Input/Demo.epf", "Архив/DemoBroken.epf", "Служебное.epf"] {
        z.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(&std::fs::read(fixture()).unwrap()).unwrap();
    }
    z.finish().unwrap();
    std::fs::write(root.join("settings.zip"), "bad").unwrap();
    std::fs::write(root.join("DemoBroken.epf"), "bad").unwrap();
    let out = root.join("report.jsonl");
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_cf-unwrapper-mcp"))
            .arg("batch")
            .arg(root)
            .args(["--include", "demo", "--name", "тест", "-o"])
            .arg(&out)
            .output()
            .unwrap()
    };
    assert!(!run().status.success());
    let data = std::fs::read_to_string(&out).unwrap();
    let rows: Vec<Value> = data
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 2);
    assert!(rows
        .iter()
        .any(|r| r["matched"] == 1 && r["archive"].is_string()));
    assert!(rows.iter().any(|r| r["error"].is_string()));
    assert!(!run().status.success());
    assert_eq!(data, std::fs::read_to_string(out).unwrap());
}

#[test]
fn cli_uses_ascii_commands_and_russian_descriptions() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cf-unwrapper-mcp"))
            .args(args)
            .output()
            .unwrap()
    };
    let help = run(&["--help"]);
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    assert!(text.contains("Команды"));
    assert!(text.contains("Показать справку"));
    for command in [
        "verify", "list", "forms", "read", "search", "analyze", "batch", "shell", "ask", "mcp",
    ] {
        assert!(text
            .lines()
            .any(|line| line.split_whitespace().next() == Some(command)));
        let sub = run(&[command, "--help"]);
        assert!(sub.status.success());
        let sub = String::from_utf8(sub.stdout).unwrap();
        assert!(sub
            .lines()
            .find(|line| line.starts_with("Использование"))
            .unwrap()
            .trim_start_matches("Использование")
            .is_ascii());
    }
    for old in [
        "проверить",
        "список",
        "формы",
        "читать",
        "поиск",
        "анализ",
        "пакет",
    ] {
        assert!(!run(&[old, "--help"]).status.success());
    }
    let out = run(&["analyze", "tests/fixtures/Module.epf", "--name", "Тест"]);
    assert!(out.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&out.stdout).unwrap()["matched"],
        1
    );
}

#[test]
fn shell_needs_a_terminal_and_ask_requires_one_method() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cf-unwrapper-mcp"))
            .args(args)
            .output()
            .unwrap()
    };
    let out = run(&["shell"]);
    assert!(!out.status.success() && out.stdout.is_empty());
    let out = run(&["ask", "Explain", "--file", "tests/fixtures/Module.epf"]);
    assert!(!out.status.success());
    let out = run(&[
        "ask",
        "Explain",
        "--file",
        "tests/fixtures/Module.epf",
        "--method",
        "Unknown",
    ]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("Уточните имя"));
}
