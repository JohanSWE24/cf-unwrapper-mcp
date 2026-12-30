# cf-unwrapper-mcp

[crates.io](https://crates.io/crates/cf-unwrapper-mcp) · [Русский](README.md) · [Schemas and examples](docs/tools.md) · [Architecture](docs/architecture.md)

[![crates.io](https://img.shields.io/crates/v/cf-unwrapper-mcp.svg?label=crates.io&cacheSeconds=300&style=flat)](https://crates.io/crates/cf-unwrapper-mcp)
[![GitHub](https://img.shields.io/github/v/release/JohanSWE24/cf-unwrapper-mcp?label=GitHub&cacheSeconds=300)](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/latest)
[![CI](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![MCP](https://img.shields.io/badge/MCP-16_tools-blue)](docs/tools.md)

## BSL analysis and batch mode

Run `cf-unwrapper-mcp analyze Module.epf --exports` or `cf-unwrapper-mcp batch ./clients --jobs 2 -o report.jsonl`. EPF, CF, CFE and UTF-8 BSL are supported. Batch mode also reads ZIP entries without extracting them. Use --exports, --modules-only or --name with --source. Check skipped entries and parser errors before interpreting missing matches. Reports use one-based source lines. For optional zero-based diagnostics pass --analyzer with a trusted path to [bsl-analyzer-app](https://github.com/itrous/bsl-analyzer/releases/tag/v0.4.11). This CLI-only extension runs on temporary copies. See [the Russian guide](README.md) for limits.

A local Rust stdio MCP server for inspecting 1C files, editing BSL and rebuilding to a new file. No 1C platform or database required. The project includes form module support and [Ollama examples](examples/vscode/START.md). Use trusted copies and validate rebuilt artifacts in a test instance.

## CLI · PowerShell and Bash

Run without arguments to start MCP over stdio. Command names and flags are in English. Help descriptions are in Russian. Commands use temporary sessions and require no editor or model. Use trusted copies. In PowerShell, run `.\cf-unwrapper-mcp.exe` from the extracted directory.

```sh
cf-unwrapper-mcp verify Module.epf
cf-unwrapper-mcp list Module.epf
cf-unwrapper-mcp forms Module.epf Demo
cf-unwrapper-mcp search Module.epf "Тест"
cf-unwrapper-mcp read Module.epf Demo
```

The read command prints UTF-8 BSL. Other commands emit JSON. Errors exit with a nonzero code. Use Object/Forms/Name for forms and objects.Raw keys in raw mode.

## VS Code · Windows x64

[GitHub releases](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases) · [Ollama and Continue](examples/vscode/START.md). Use the latest archive for the complete CLI.

## Installation for other clients

Use stable Rust and a C toolchain for static zlib. Choose one installation source.

```sh
# crates.io
cargo install cf-unwrapper-mcp --locked
# GitHub
cargo install --git https://github.com/JohanSWE24/cf-unwrapper-mcp --locked
# Local checkout
cargo install --path . --locked
```

Check the installation with `cf-unwrapper-mcp --version`.

Merge the sample for [Claude Desktop](examples/mcp_config_examples/claude_desktop.json), [Cursor](examples/mcp_config_examples/cursor.json), [VS Code](examples/mcp_config_examples/vscode.json) or [Continue](examples/mcp_config_examples/continue.yaml) into your local client settings. Set the absolute executable path and restart the client. A stand-alone process waits for input on stdin.

## Workflow

Unpack a trusted file. Pass the returned dir_path to list_objects and use its object paths for reading and writing. Read the entire module before replacing it. Repack to an unused path of the original type, verify, then clean up. Session paths expire when the process exits. Poll job_status using only job_id until state is done or failed.

| Tool | Purpose | Example arguments |
|---|---|---|
| [analyze_bsl](docs/tools.md#analyze_bsl) | Parse declarations in the original file | `{"file_path":"/work/Demo.epf"}` |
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

rmcp dispatches requests to two Tokio blocking workers. Each session has a UUID, original file, byte count and creation time. CF, CFE and EPF use Designer XML with separate BSL. The experimental ERF adapter uses raw container entries. Choose an objects.Raw key and use text as module_name. ERF metadata and forms are unavailable. EPF falls back to raw entries if the XML export fails or skips entries. Raw mode exposes standalone text and module entries only. Real ERF files remain untested. Skipped exports and refused imports block XML rebuilds. Binary identity, signatures, platform acceptance and syntax are outside verify's scope.

Set CF_UNWRAPPER_MCP_TEMP_DIR to an absolute private directory. CF_UNWRAPPER_MCP_MAX_AGE_HOURS enables startup cleanup of old unlocked sessions. RUST_LOG controls stderr diagnostics. The 16 MiB text limit does not bound total decompression or memory usage. Keep the process isolated from sensitive files.

MIT · cf-unwrapper-mcp contributors. Thanks to [RunetX](https://github.com/RunetX/cf-unwrapper) and [sergeyfedyakov](https://github.com/sergeyfedyakov/v8unpack-mcp).
