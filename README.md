# cf-unwrapper-mcp

[English](README.en.md) · [Справка CLI](docs/cli.md) · [Инструменты MCP](docs/tools.md)

[![crates.io](https://img.shields.io/crates/v/cf-unwrapper-mcp.svg?label=crates.io&cacheSeconds=300&style=flat)](https://crates.io/crates/cf-unwrapper-mcp)
[![GitHub](https://img.shields.io/github/v/release/JohanSWE24/cf-unwrapper-mcp?label=GitHub&cacheSeconds=300)](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/latest)
[![CI](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![MCP](https://img.shields.io/badge/MCP-16_tools-blue)](docs/tools.md)
Найдите процедуры и функции BSL в файлах 1С, посмотрите код и задайте вопрос локальной модели. Для поиска и отчётов достаточно самой утилиты. Она читает EPF, CF, CFE и BSL без запуска 1С.

## Первый запуск в Windows

[Скачайте ZIP для Windows x64](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/latest). Распакуйте папку `CF-MCP`, откройте в ней PowerShell и выполните

```powershell
.\cf-unwrapper-mcp.exe shell .\Module.epf
```

В комплекте есть учебный файл с одной процедурой. Введите `/method Тест`, чтобы увидеть её код. Клавиша Esc возвращает в PowerShell.

Для установки через Cargo на Windows, Linux или macOS выполните

```sh
cargo install cf-unwrapper-mcp --locked
cf-unwrapper-mcp
```

## Вопросы по коду

Запустите [Ollama](https://ollama.com/) и проверьте модели командой `ollama list`. Если нужной модели нет, выполните `ollama pull llama3.1:8b`.

| В терминале приложения | Что произойдёт |
|---|---|
| `/open Module.epf` | Откроется список методов |
| `/method Тест` | Выбранный фрагмент появится на экране |
| `/models` и `/model llama3.1:8b` | Просмотр и выбор модели |
| `/clear` | Сброс файла, выбранного кода и истории ввода |
| `/help` и `/exit` | Справка и выход |

Введите вопрос, например «Какие параметры принимает процедура?». В локальную Ollama на `127.0.0.1:11434` уйдут вопрос и выбранный метод до 6000 символов. Без выбора метода отправляется только вопрос. Каждый запрос независим.

## Команды PowerShell

Из папки с EXE можно работать без интерактивного экрана.

```powershell
.\cf-unwrapper-mcp.exe analyze .\Module.epf --exports
.\cf-unwrapper-mcp.exe ask "Что делает процедура?" --file .\Module.epf --method Тест
.\cf-unwrapper-mcp.exe batch . --include Module --jobs 2 -o .\Report.jsonl
.\cf-unwrapper-mcp.exe help batch
```

`batch` проверяет каталог и ZIP. Для каждого файла в отчёте будет отдельная строка JSON. Используйте новое имя отчёта. Для проверки всех поддерживаемых файлов уберите `--include Module`.

## Подключение редактора

- **VS Code** — откройте папку `CF-MCP` целиком. В ней есть [конфигурация MCP](examples/vscode/.vscode/mcp.json).
- **Continue и Ollama** — [настройка локальной модели и автозапуска PowerShell](examples/vscode/START.md).
- **Другие клиенты** — готовые настройки для [Cursor](examples/mcp_config_examples/cursor.json), [Claude Desktop](examples/mcp_config_examples/claude_desktop.json) и [VS Code](examples/mcp_config_examples/vscode.json).

Для ручной настройки выберите stdio, команду `cf-unwrapper-mcp` и аргумент `mcp`. Через MCP можно читать и менять модули, сравнивать версии и собирать копии. Открывайте только доверенные файлы и храните оригинал отдельно.

[BSL Analyzer и фильтры](docs/cli.md) · [Пример правки](examples/basic_usage.md) · [Ограничения](docs/architecture.md) · [Безопасность](SECURITY.md) · [Изменения](CHANGELOG.md)

Ядро [cf-unwrapper](https://github.com/RunetX/cf-unwrapper) · [Ratatui](https://ratatui.rs/) · [Rig](https://rig.rs/) · [MIT](LICENSE)
