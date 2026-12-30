# cf-unwrapper-mcp

[Русский](README.md) · [Schemas and examples](docs/tools.md) · [Architecture](docs/architecture.md)

A local Rust stdio MCP server for inspecting 1C files, editing BSL and rebuilding to a new file. No 1C platform or database required. Version 0.1.0 is a preview. Use trusted copies and validate rebuilt artifacts in a test instance.

## VS Code · Windows x64

**[Download the portable workspace (ZIP, 6.4 MiB)](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/download/preview-0.1.0/cf-unwrapper-mcp-0.1.0-vscode-win64.zip)**

Extract the archive anywhere and open the `CF-MCP` folder in VS Code. It includes the server, `.vscode/mcp.json`, a sample `Module.epf` and a quick check in `START.md`.

## Installation for other clients

Use stable Rust and a C toolchain for static zlib. Choose one installation source. Until the first registry release is available, install from GitHub.

```sh
# GitHub
cargo install --git https://github.com/JohanSWE24/cf-unwrapper-mcp --locked
# crates.io once 0.1.0 is published
cargo install cf-unwrapper-mcp --version 0.1.0 --locked
# Local checkout
cargo install --path . --locked
```

Check the installation with `cf-unwrapper-mcp --version`.

Merge the sample for [Claude Desktop](examples/mcp_config_examples/claude_desktop.json), [Cursor](examples/mcp_config_examples/cursor.json), [VS Code](examples/mcp_config_examples/vscode.json) or [Continue](examples/mcp_config_examples/continue.yaml) into your local client settings. Set the absolute executable path and restart the client. A stand-alone process waits for input on stdin.

## Workflow

Unpack a trusted file. Pass the returned dir_path to list_objects and use its object paths for reading and writing. Read the entire module before replacing it. Repack to an unused path of the original type, verify, then clean up. Session paths expire when the process exits. Poll job_status using only job_id until state is done or failed.

| Tool | Purpose | Example arguments |
|---|---|---|
| [unpack](docs/tools.md#unpack) | Export a trusted 1C file to Designer XML | `{"file_path":"/work/Demo.epf"}` |
| [unpack_async](docs/tools.md#unpack_async) | Queue an export and return a job ID | `{"file_path":"/work/Demo.epf"}` |
| [job_status](docs/tools.md#job_status) | Poll an export job | `{"job_id":"0253d846-f65a-475c-acfe-da1f01cb606c"}` |
| [list_objects](docs/tools.md#list_objects) | Group metadata XML by object type | `{"dir_path":"/tmp/session/xml"}` |
| [get_metadata](docs/tools.md#get_metadata) | Read an object descriptor as XML | `{"dir_path":"/tmp/session/xml","object_path":"Demo"}` |
| [read_module](docs/tools.md#read_module) | Read BSL, optionally by inclusive line pairs | `{"dir_path":"/tmp/session/xml","object_path":"Demo","ranges":[[1,1]]}` |
| [write_module](docs/tools.md#write_module) | Replace a BSL module or create ObjectModule | `{"dir_path":"/tmp/session/xml","object_path":"Demo","module_name":"ObjectModule","content":"Процедура Тест() Экспорт\nКонецПроцедуры\n"}` |
| [list_forms](docs/tools.md#list_forms) | List form descriptors | `{"dir_path":"/tmp/session/xml","object_path":"Demo"}` |
| [read_form](docs/tools.md#read_form) | Read managed form XML | `{"dir_path":"/tmp/session/xml","object_path":"Demo","form_name":"Main"}` |
| [search](docs/tools.md#search) | Find literal text in BSL and XML | `{"dir_path":"/tmp/session/xml","query":"тест","case_sensitive":false}` |
| [diff](docs/tools.md#diff) | Compare files, optionally with unified text patches | `{"dir_a":"/tmp/session/xml","dir_b":"/tmp/second/xml","full":true}` |
| [repack](docs/tools.md#repack) | Build and verify a new file without overwriting | `{"dir_path":"/tmp/session/xml","output_path":"/work/out.epf"}` |
| [cleanup](docs/tools.md#cleanup) | Delete a session or explicitly all sessions | `{"dir_path":"/tmp/session/xml"}` |
| [info](docs/tools.md#info) | Inspect a file or session | `{"path":"/work/Demo.epf"}` |
| [verify](docs/tools.md#verify) | Parse the container and metadata | `{"file_path":"/work/Demo.epf"}` |

## Operation and limitations

rmcp dispatches requests to two Tokio blocking workers. Each session has a UUID, original file, byte count and creation time. CF, CFE and EPF use Designer XML with separate BSL. The experimental ERF adapter uses raw container entries. Choose an objects.Raw key and use text as module_name. ERF metadata and forms are unavailable. Only synthetic raw-mode tests have run. Skipped exports and refused imports block XML rebuilds. Binary identity, signatures, platform acceptance and syntax are outside verify's scope.

Set CF_UNWRAPPER_MCP_TEMP_DIR to an absolute private directory. CF_UNWRAPPER_MCP_MAX_AGE_HOURS enables startup cleanup of old unlocked sessions. RUST_LOG controls stderr diagnostics. The 16 MiB text limit does not bound total decompression or memory usage. Keep the process isolated from sensitive files.

MIT · cf-unwrapper-mcp contributors. Thanks to [RunetX](https://github.com/RunetX/cf-unwrapper) and [sergeyfedyakov](https://github.com/sergeyfedyakov/v8unpack-mcp).
