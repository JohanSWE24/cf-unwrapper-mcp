# cf-unwrapper-mcp

[English](README.en.md) · [Инструменты](docs/tools.md) · [Пример](examples/basic_usage.md) · [Архитектура](docs/architecture.md)

[![crates.io](https://img.shields.io/crates/v/cf-unwrapper-mcp)](https://crates.io/crates/cf-unwrapper-mcp)
[![MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![CI](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml/badge.svg)](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions)
![Stars](https://img.shields.io/github/stars/JohanSWE24/cf-unwrapper-mcp)

Локальный MCP-сервер на Rust для чтения и правки модулей 1С. Работает без установки платформы 1С и подключения к информационной базе. Клиент запускает отдельный процесс через stdio. Сервер работает с копией и сохраняет результат только по новому пути.

**0.1.0 · предварительная версия.** Для CF, CFE и EPF движок создаёт Designer XML, BSL и файлы ресурсов. Для ERF доступен экспериментальный режим записей контейнера. Используйте доверенные копии. Проверяйте результат в тестовой базе перед эксплуатацией.

## VS Code · Windows x64

**[Скачать готовую папку CF-MCP (ZIP, 6,4 МБ)](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/download/preview-0.1.0/cf-unwrapper-mcp-0.1.0-vscode-win64.zip)** · [Инструкция](examples/vscode/START.md)

Распакуйте архив в удобное место и откройте папку `CF-MCP` в VS Code через **Файл → Открыть папку**. Внутри уже есть сервер, конфигурация `.vscode/mcp.json` и тестовая обработка `Module.epf`. Для проверки откройте `START.md`.

## Установка для других клиентов

Распакуйте готовый Windows-архив в `C:\Tools\cf-unwrapper-mcp`. Проверьте запуск в PowerShell.

```powershell
& "C:\Tools\cf-unwrapper-mcp\cf-unwrapper-mcp.exe" --version
```

Для сборки из исходников нужны Git, актуальный Rust stable и компилятор C для статической zlib из зависимостей ядра. В Windows подойдёт Visual Studio Build Tools с рабочей нагрузкой C++. Из корня проекта выполните одну из команд установки.

```sh
cargo install --path . --locked
# После публикации на GitHub
cargo install --git https://github.com/JohanSWE24/cf-unwrapper-mcp --locked
# После выхода на crates.io
cargo install cf-unwrapper-mcp --locked
```

## Подключение

Вставьте запись в существующий конфиг клиента, сохранив другие серверы. Для установки через Cargo подставьте полный путь из `(Get-Command cf-unwrapper-mcp).Source`. В Windows путь по умолчанию находится в каталоге пользователя под `.cargo\bin`.

| Клиент | Пример | Куда добавить |
|---|---|---|
| Claude Desktop | [JSON](examples/mcp_config_examples/claude_desktop.json) | Настройки разработчика → Edit Config → mcpServers |
| Cursor | [JSON](examples/mcp_config_examples/cursor.json) | .cursor/mcp.json → mcpServers |
| VS Code | [JSON](examples/mcp_config_examples/vscode.json) | .vscode/mcp.json → servers |
| Continue | [YAML](examples/mcp_config_examples/continue.yaml) | Секция mcpServers локального профиля |

Для Claude Desktop и Cursor базовый пример одинаков.

```json
{
  "mcpServers": {
    "cf-unwrapper": {
      "command": "C:\\Tools\\cf-unwrapper-mcp\\cf-unwrapper-mcp.exe",
      "args": []
    }
  }
}
```

Перезапустите клиент, включите сервер и проверьте список инструментов. При прямом запуске без флагов процесс ждёт JSON-RPC в stdin. Для первой проверки попросите клиента открыть копию Module.epf, вывести список объектов, прочитать Demo/ObjectModule и удалить сессию. Передайте абсолютный путь.

## Контракт

Замените примеры путей реальными значениями. После unpack используйте ровно тот dir_path, который вернул сервер в этом процессе. Все операции возвращают status. Для фоновой работы проверяйте также state. При ошибке операции читайте message. Подробные схемы и ответы приведены в [справочнике](docs/tools.md).

| Tool | Назначение | Пример arguments |
|---|---|---|
| [unpack](docs/tools.md#unpack) | Распаковать в новую сессию | `{"file_path":"/work/Demo.epf"}` |
| [unpack_async](docs/tools.md#unpack_async) | Поставить распаковку в очередь | `{"file_path":"/work/Demo.epf"}` |
| [job_status](docs/tools.md#job_status) | Проверить состояние задания | `{"job_id":"0253d846-f65a-475c-acfe-da1f01cb606c"}` |
| [list_objects](docs/tools.md#list_objects) | Сгруппировать описания по каталогам | `{"dir_path":"/tmp/session/xml"}` |
| [get_metadata](docs/tools.md#get_metadata) | Прочитать XML объекта | `{"dir_path":"/tmp/session/xml","object_path":"Demo"}` |
| [read_module](docs/tools.md#read_module) | Прочитать BSL целиком или по строкам | `{"dir_path":"/tmp/session/xml","object_path":"Demo","ranges":[[1,1]]}` |
| [write_module](docs/tools.md#write_module) | Заменить весь текст модуля | `{"dir_path":"/tmp/session/xml","object_path":"Demo","module_name":"ObjectModule","content":"Процедура Тест() Экспорт\nКонецПроцедуры\n"}` |
| [list_forms](docs/tools.md#list_forms) | Получить имена форм | `{"dir_path":"/tmp/session/xml","object_path":"Demo"}` |
| [read_form](docs/tools.md#read_form) | Прочитать XML управляемой формы | `{"dir_path":"/tmp/session/xml","object_path":"Demo","form_name":"Main"}` |
| [search](docs/tools.md#search) | Найти подстроку в XML и BSL | `{"dir_path":"/tmp/session/xml","query":"тест","case_sensitive":false}` |
| [diff](docs/tools.md#diff) | Сравнить содержимое двух сессий | `{"dir_a":"/tmp/session/xml","dir_b":"/tmp/second/xml","full":true}` |
| [repack](docs/tools.md#repack) | Собрать и проверить новый файл | `{"dir_path":"/tmp/session/xml","output_path":"/work/out.epf"}` |
| [cleanup](docs/tools.md#cleanup) | Удалить одну сессию или все | `{"dir_path":"/tmp/session/xml"}` |
| [info](docs/tools.md#info) | Получить размер файла или сведения о сессии | `{"path":"/work/Demo.epf"}` |
| [verify](docs/tools.md#verify) | Проверить разбор контейнера | `{"file_path":"/work/Demo.epf"}` |

## Настройки и ограничения

| Переменная | Значение |
|---|---|
| CF_UNWRAPPER_MCP_TEMP_DIR | Абсолютный путь к личному временному каталогу. По умолчанию системный temp |
| CF_UNWRAPPER_MCP_MAX_AGE_HOURS | Целое число часов. При старте удаляются просроченные каталоги с доступной блокировкой. По умолчанию выключено |
| RUST_LOG | Фильтр tracing, например warn или info. Журнал идёт в stderr |

rmcp разбирает запросы. Tokio допускает две блокирующие операции одновременно. Реестр хранит исходный путь, размер, время и UUID. После завершения процесса временные изменения теряются. При аварии могут остаться файлы. Сохраните результат до cleanup.

- Объекты определяются по структуре XML. Старые формы, защищённые модули и некоторые типы метаданных могут быть недоступны. При пропусках экспорта или отказах импорта пересборка блокируется.
- Для ERF берите ключ из objects.Raw и указывайте module_name равным text. Поддерживаются открытые UTF-8 записи text. XML форм и объектов ERF недоступен. Настоящие отчёты 1С ещё не проверены.
- Сборка не гарантирует идентичность байтов и сохранение подписей. verify проверяет разбор, не запускает код и не валидирует синтаксис BSL.
- Размер одного текста ограничен 16 МиБ. Большие контейнеры читаются в память. Общей квоты распаковки нет. Не открывайте недоверенные данные.
- [Сравнение с v8unpack-mcp](docs/comparison-v8unpack.md) описывает отличия XML и JSON. Замеров для утверждения о превосходстве скорости пока нет.

## Авторы и лицензия

Участники cf-unwrapper-mcp · [MIT](LICENSE). Спасибо [RunetX](https://github.com/RunetX/cf-unwrapper) за ядро и [sergeyfedyakov](https://github.com/sergeyfedyakov/v8unpack-mcp) за пример MCP-интерфейса. [Разработка](CONTRIBUTING.md) · [Безопасность](SECURITY.md) · [Изменения](CHANGELOG.md).
