# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.2.0] - 2027-01-02

- В терминале открывается диалог Ratatui. Для MCP доступна явная команда `mcp`, запуск через каналы без аргументов сохранён.
- Команда `ask` и интерактивный режим используют Rig для связи с локальной Ollama.
- Вместо фиксированного набора имён используйте `batch --include Demo`. Повторяйте параметр для нескольких вариантов.

## [0.1.3] - 2026-12-30

- Команды и ключи CLI теперь только на английском. Описания в справке остались на русском.
- Обновлены примеры PowerShell, инструкция для VS Code и сообщения с подсказками. Для одного файла используйте `analyze`, для каталога или ZIP — `batch`.

## [0.1.2] - 2026-12-30

- Добавлены русская справка и русские варианты команд CLI.
- Добавлены прямой анализ модулей и форм через tree-sitter-bsl, инструмент analyze_bsl и выбор конкретного метода для Ollama.
- Пакетный обход каталогов и ZIP с фильтрацией файлов, отчётом JSONL и отдельной диагностикой через bsl-analyzer-app.

## [0.1.1] - 2026-12-30

- Add shell commands verify, list, forms, read and search. No arguments starts MCP.

- Read, search and edit open managed and ordinary form modules in XML sessions.
- Fall back to raw EPF records on incomplete XML exports. Report the session format and fallback flag.
- Add a PowerShell read-only smoke test and a Continue configuration for local Ollama.

## [0.1.0] - 2026-12-30

### Added

- Initial 0.1.0 preview with 15 stdio tools, per-process sessions and asynchronous exports.
- Designer XML for CF, CFE and EPF. Experimental raw container mode for ERF.
- Synthetic fixtures, integration tests, client examples and build workflows.
