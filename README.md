# cf-unwrapper-mcp

MCP-сервер и консольная утилита на Rust для работы с файлами 1С без запуска платформы. Находит процедуры и функции BSL, читает модули, сравнивает две версии и собирает изменённую копию.

[![crates.io](https://img.shields.io/crates/v/cf-unwrapper-mcp.svg?label=crates.io&cacheSeconds=300&style=flat)](https://crates.io/crates/cf-unwrapper-mcp)
[![GitHub](https://img.shields.io/github/v/release/JohanSWE24/cf-unwrapper-mcp?label=GitHub&cacheSeconds=300)](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/latest)
[![CI](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![MCP](https://img.shields.io/badge/MCP-16_tools-blue)](docs/tools.md)

[Установка](#установка) · [Claude Code](docs/claude-code.md) · [Codex](docs/codex.md) · [Локальная LLM](docs/ollama.md) · [Справка CLI](docs/cli.md) · [English](README.en.md)

## Возможности

| Задача | Инструменты MCP |
|---|---|
| Найти методы, параметры и строки объявления прямо в исходном файле | `analyze_bsl` |
| Проверить контейнер, узнать размер файла или сведения о сессии | `verify`, `info` |
| Распаковать файл сразу или в фоне, проверить ход задачи | `unpack`, `unpack_async`, `job_status` |
| Найти объекты и прочитать метаданные | `list_objects`, `get_metadata` |
| Получить список форм и прочитать описание формы | `list_forms`, `read_form` |
| Найти текст в BSL и XML, прочитать или заменить модуль | `search`, `read_module`, `write_module` |
| Сравнить две распакованные версии | `diff` |
| Собрать копию и удалить временные файлы сессии | `repack`, `cleanup` |

[Параметры и примеры вызова всех 16 инструментов](docs/tools.md)

### Рабочий цикл

**Найти процедуру.** Вызовите `analyze_bsl` с абсолютным путём к файлу EPF, CF, CFE или BSL. Параметр `name` ищет по части имени, `exports` оставляет экспортные методы, а `source` вместе с `name` добавляет код. Распаковывать файл в каталог не требуется.

**Изменить модуль и собрать копию.**

1. Откройте контейнер через `unpack`. Сохраните `dir_path` и проверьте `format`. Для большого файла используйте `unpack_async` и опрашивайте `job_status` по `job_id`. При `state = done` каталог находится в `result.dir_path`.
2. Получите путь объекта через `list_objects`. Прочитайте модуль целиком через `read_module`. Инструмент `write_module` заменяет весь текст модуля.
3. Передайте в `repack` новый абсолютный путь с исходным расширением. Проверьте копию через `verify` и повторно откройте её для проверки правки.
4. Вызовите `cleanup` для каждой открытой сессии. Каталоги сессий доступны только в создавшем их процессе.

[Пример правки](examples/basic_usage.md) · [Обмен JSON-RPC](docs/examples/stdio.md) · [Архитектура](docs/architecture.md)

## Установка

**Windows x64.** Скачайте [ZIP из последнего релиза](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/latest) и распакуйте папку `CF-MCP` в `C:\Tools`. В комплекте есть EXE, учебная обработка и настройки VS Code. Проверьте в PowerShell

```powershell
Set-Location C:\Tools\CF-MCP
.\cf-unwrapper-mcp.exe --version
.\cf-unwrapper-mcp.exe analyze .\Module.epf --exports
```

В результате ожидаются `matched = 1` и процедура `Тест` в модуле объекта `Demo`.

**Windows, Linux и macOS через Cargo.** Для сборки нужны Rust stable и компилятор C.

```sh
cargo install cf-unwrapper-mcp --locked
cf-unwrapper-mcp --version
```

## Подключение

Claude Code и Codex сами запускают сервер через stdio. В командах ниже используется EXE из Windows-архива. Для установки через Cargo замените путь в кавычках на `cf-unwrapper-mcp`. Последний аргумент `mcp` оставьте.

### Claude Code

```powershell
claude mcp add --transport stdio --scope user cf-unwrapper -- "C:\Tools\CF-MCP\cf-unwrapper-mcp.exe" mcp
claude mcp get cf-unwrapper
```

Ожидаемый статус — `Connected`. [Настройка Claude Code для пользователя или проекта](docs/claude-code.md)

### Codex

```powershell
codex mcp add cf-unwrapper -- "C:\Tools\CF-MCP\cf-unwrapper-mcp.exe" mcp
codex mcp list
```

Откройте новую сессию Codex и введите `/mcp`. [Настройка Codex через CLI и config.toml](docs/codex.md)

Для проверки в любом из этих клиентов отправьте запрос

> Вызови analyze_bsl для C:\Tools\CF-MCP\Module.epf с exports=true. Покажи имена экспортных методов и номера строк. Файл не изменяй.

### Локальная LLM через Ollama

Запустите Ollama. Если `llama3.1:8b` ещё не установлена, выполните `ollama pull llama3.1:8b`. В папке `CF-MCP` выполните

```powershell
ollama list
.\cf-unwrapper-mcp.exe shell .\Module.epf
```

Введите `/method Тест`, затем задайте вопрос о процедуре. Терминал обращается к Ollama напрямую. Для доступа модели ко всем инструментам MCP используйте Continue в режиме Agent.

[Ollama, команда ask и подключение Continue](docs/ollama.md) · [VS Code и автозапуск PowerShell](examples/vscode/START.md) · [Cursor](examples/mcp_config_examples/cursor.json) · [Claude Desktop](examples/mcp_config_examples/claude_desktop.json)

## Массовый анализ без модели

В PowerShell из папки с EXE выполните

```powershell
.\cf-unwrapper-mcp.exe batch . --exports --jobs 2 -o .\Report.jsonl
```

В отчёте будет по строке JSON на файл. Команда обходит вложенные папки и читает ZIP. Для повторного запуска выберите новое имя отчёта. Параметр `--include Module` ограничивает выборку по имени файла.

[Фильтры, формат отчёта и внешний BSL Analyzer](docs/cli.md)

## Ограничения

- В режиме `xml` доступны объекты Designer. Если экспорт EPF неполный, возможен переход в `raw`. В этом режиме используйте пути из `objects.Raw`. Поддержка ERF экспериментальная.
- Закрытые модули могут быть недоступны. Проверяйте `skipped` и `parse_errors`, особенно при пустом результате поиска.
- `verify` проверяет структуру контейнера. Для проверки поведения изменений откройте копию в тестовой базе 1С. Сборка может изменить двоичное представление и подписи.
- Работайте с доверенными копиями. Подключённый MCP-клиент может передавать содержимое модулей выбранной модели. [Правила безопасности](SECURITY.md)

## Сборка и тесты

В корне репозитория выполните

```sh
cargo build --release --locked
cargo test --locked --all-features
cargo run --locked -- analyze tests/fixtures/Module.epf --exports
```

[Проверка сборки](docs/verification.md) · [История версий](CHANGELOG.md) · [Разработка](CONTRIBUTING.md) · [Лицензия MIT](LICENSE)

Ядро [cf-unwrapper](https://github.com/RunetX/cf-unwrapper) · [tree-sitter-bsl](https://github.com/alkoleft/tree-sitter-bsl) · [Ratatui](https://ratatui.rs/) · [Rig](https://rig.rs/)

Структура руководства и подход к работе с сессиями вдохновлены [v8unpack-mcp](https://github.com/sergeyfedyakov/v8unpack-mcp).
