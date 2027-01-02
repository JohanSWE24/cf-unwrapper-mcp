# cf-unwrapper-mcp

[Русский](README.md) · [Claude Code](docs/claude-code.md) · [Codex](docs/codex.md) · [Ollama](docs/ollama.md) · [crates.io](https://crates.io/crates/cf-unwrapper-mcp) · [Windows x64](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/latest)

Browse BSL methods in EPF, CF, CFE and UTF-8 BSL files without running 1C. The Windows ZIP includes a sample Module.epf and a VS Code workspace.

```sh
cargo install cf-unwrapper-mcp --locked
cf-unwrapper-mcp shell Module.epf
```

In the terminal, type `/method Тест` to select the sample procedure. Use `/models` to check local Ollama and `/model llama3.1:8b` to select a model. Each question sends only the question and the selected method (up to 6000 characters) to the local daemon. Use `/clear` to detach the file and Esc to quit. The interface is in Russian.

```sh
cf-unwrapper-mcp analyze Module.epf --exports
cf-unwrapper-mcp batch . --include Module -o Report.jsonl
cf-unwrapper-mcp ask "Explain this method" --file Module.epf --method Тест
```

For editor integration use `cf-unwrapper-mcp mcp` over stdio. Piped input without arguments still starts the server. Use trusted copies only. MCP tools can modify modules and rebuild containers.

[VS Code](examples/mcp_config_examples/vscode.json) · [Cursor](examples/mcp_config_examples/cursor.json) · [Claude Desktop](examples/mcp_config_examples/claude_desktop.json) · [Tools](docs/tools.md) · [MIT](LICENSE)
