# Проверка версии 0.2.0

1. Выполните `cargo test --locked --all-features`. Тесты не требуют установленной модели.
2. Запустите `cargo run --locked -- shell tests/fixtures/Module.epf`. Введите `/method Тест`, проверьте текст процедуры и выйдите через Esc.
3. Если Ollama запущена, выполните `cargo run --locked -- ask "Что делает метод?" --file tests/fixtures/Module.epf --method Тест`. Для другой локальной модели укажите `--model`.
4. В папке Windows из ZIP выполните `.\Test-Ollama.ps1 -McpOnly`. Ожидается список из 16 инструментов и чтение учебного модуля.

# Проверка версии 0.1.3

Локальные тесты охватывают английские команды CLI, русскую справку, фильтры, JSONL, ZIP, отказ перезаписи, ошибки входных данных и MCP через stdio. Для проверки внешнего анализатора использован bsl-analyzer-app 0.4.11 на Linux и тестовый Module.epf. Встроенный анализатор протестирован на 25 файлах EPF, включая копии. Разбор отдельных конструкций может быть неполным. Проверяйте parse_errors и skipped.

Пример проверки с чистой сборкой

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-features
cargo run --locked -- analyze tests/fixtures/Module.epf --exports
```

# Проверка версии 0.1.0

На Linux x86_64 с Rust stable выполнены cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings и cargo test --locked --all-features. Пройдены 2 модульных и 5 интеграционных тестов. MCP-клиент из tests/integration.rs запускает реальный сервер по stdio. Проверены открытие и повторная сборка небольших CF, CFE, EPF, асинхронный экспорт, очистка, отказ перезаписи, чтение добавленного XML формы, поиск, сравнение и обработка неверных путей.

Тест raw использует синтетический контейнер с изменённым расширением. Он не подтверждает совместимость реальных внешних отчётов. Для проверки перед внедрением используйте копию своего ERF и отдельную базу. Поддержка Designer XML для ERF отсутствует.

Windows x64 собран кросс-компиляцией с целью x86_64-pc-windows-gnu. В [GitHub Actions](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/runs/52690527313) тесты сервера прошли на Windows, Linux и macOS. Отдельно скачиваемый EXE в графическом клиенте, большие базы и загрузка в платформу 1С не проверялись. Команда cargo publish --dry-run проверила упаковку без публикации.
