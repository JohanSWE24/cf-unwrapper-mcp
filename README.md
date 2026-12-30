# cf-unwrapper-mcp

[English](README.en.md) · [Инструменты](docs/tools.md) · [Пример](examples/basic_usage.md) · [Архитектура](docs/architecture.md)

[![crates.io](https://img.shields.io/crates/v/cf-unwrapper-mcp.svg?label=crates.io&cacheSeconds=300&style=flat)](https://crates.io/crates/cf-unwrapper-mcp)
[![GitHub](https://img.shields.io/github/v/release/JohanSWE24/cf-unwrapper-mcp?label=GitHub&cacheSeconds=300)](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/latest)
[![CI](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/JohanSWE24/cf-unwrapper-mcp/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![MCP](https://img.shields.io/badge/MCP-16_tools-blue)](docs/tools.md)

CLI и MCP-сервер для работы с файлами 1С. Утилита находит процедуры и функции BSL в отдельных файлах, каталогах и ZIP. Через MCP можно редактировать модули в копии и собирать новый контейнер. Для встроенного анализа не нужны платформа 1С, редактор или языковая модель.

## Установка и обновление

```powershell
cargo install cf-unwrapper-mcp --locked
cf-unwrapper-mcp --version
cf-unwrapper-mcp --help
```

[Скачать сборку Windows x64](https://github.com/JohanSWE24/cf-unwrapper-mcp/releases/latest) · [Настроить Ollama и Continue](examples/vscode/START.md)

В готовой сборке откройте PowerShell в папке `CF-MCP` и используйте `.\cf-unwrapper-mcp.exe` вместо `cf-unwrapper-mcp`. Без аргументов запускается MCP-сервер, который ждёт запросы через стандартный ввод.

## Команды CLI

| Команда | Назначение |
|---|---|
| `verify <FILE>` | Проверить структуру контейнера без выполнения BSL |
| `list <FILE>` | Получить список объектов Designer или путей к записям RAW |
| `forms <FILE> <OBJECT>` | Перечислить формы объекта Designer |
| `read <FILE> <OBJECT>` | Прочитать код модуля объекта или формы |
| `search <FILE> <QUERY>` | Найти текст в доступных модулях и XML |
| `analyze <FILE>` | Найти объявления процедур и функций в EPF, CF, CFE или BSL |
| `batch <FOLDER>` | Проверить каталог или ZIP и сформировать отчёт JSONL |
| `help <COMMAND>` | Показать справку по команде |

Имена команд и ключей пишутся по-английски. Пути, имена объектов и поисковые запросы могут содержать кириллицу. Например, `cf-unwrapper-mcp help analyze` покажет параметры анализа.

## Анализ одного файла

В PowerShell укажите путь к обработке. Пример выводит экспортные методы с номерами строк.

```powershell
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$file = 'C:\Test\Demo.epf'
$r = cf-unwrapper-mcp analyze $file --exports | ConvertFrom-Json
$r | Select-Object module_count, matched, parse_errors, skipped
$r.modules | ForEach-Object {
    $_.module
    $_.methods | Format-Table kind, name, line, end_line
}
```

Команда `analyze` читает открытые модули напрямую по метаданным, даже если выгрузка XML завершилась с ошибкой. Для отдельных файлов BSL используйте UTF-8.

- `--modules-only` выводит список модулей без разбора методов.
- `--exports` оставляет только экспортные процедуры и функции.
- `--name` ищет по части имени без учёта регистра. Например, `--name 'ПослеФормирования'`.
- `--source` вместе с `--name` добавляет код найденных методов в отчёт. По умолчанию исходный код в отчёт не попадает.


Встроенный анализатор использует [tree-sitter-bsl](https://github.com/alkoleft/tree-sitter-bsl). Номера строк начинаются с 1. Поле `matched` считает объявления, включая одноимённые в разных модулях. При фильтрации `module_count` показывает общее число прочитанных модулей. Проверьте `skipped` и `parse_errors` перед выводом об отсутствии метода. Ошибки разбора могут быть вызваны особенностями грамматики. В каждом модуле возвращаются первые 50 позиций ошибок. Список объявлений не подтверждает вызов метода при исполнении.

## Массовая проверка

Пример собирает экспортные методы клиентских обработок. Уберите `--exports`, чтобы включить внутренние процедуры и функции.

```powershell
cf-unwrapper-mcp batch 'D:\Clients' --vfk --exports --jobs 2 -o 'D:\Report.jsonl'
Get-Content 'D:\Report.jsonl' -Encoding UTF8 | ForEach-Object { $_ | ConvertFrom-Json } |
  Where-Object { $_.matched -gt 0 -or $_.error } |
  Select-Object archive, path, matched, parse_errors, error
```

Укажите новый путь для отчёта. Каждый файл даёт отдельную строку JSON. Для ZIP сохраняются путь к архиву и имя записи. Отчёт пишется по мере обработки. Ошибка файла фиксируется в поле `error`, остальные задания продолжаются, итоговый код выхода будет ненулевым. Сводка и прогресс по файлам и архивам идут в stderr.

- Без `--vfk` проверяются все поддерживаемые файлы. С ним отбираются имена, содержащие ВнешниеФункции_Клиент, ВФК или Робот. Пробелы, регистр и подчёркивания игнорируются.
- Каталоги «Архив», ссылки при обходе и settings.zip пропускаются. ZIP читается в памяти без извлечения на диск. Вложенные архивы и RAR не разбираются. Копии по разным путям учитываются отдельно.
- Лимит одного входного файла или записи составляет 512 МиБ, сумма выбранных записей ZIP ограничена 4 ГиБ. Доступно 1–16 потоков, по умолчанию 2. Для крупных конфигураций начните с одного. Используйте доверенные файлы.

## Расширенная диагностика BSL Analyzer

Для дополнительной проверки скачайте [bsl-analyzer-app версии 0.4.11](https://github.com/itrous/bsl-analyzer/releases/tag/v0.4.11) под свою ОС. Исполняемый файл устанавливается отдельно. Передавайте путь к доверенному приложению только через CLI.

```powershell
$analyzer = 'C:\Tools\bsl-analyzer-app-windows-amd64.exe'
$r = cf-unwrapper-mcp analyze $file --analyzer $analyzer | ConvertFrom-Json
$r.analyzer
$r.modules | ForEach-Object { $_.diagnostics }
```

Ключ `--analyzer` доступен и в команде `batch`. Для каждого файла утилита сохраняет открытые модули во временный каталог, запускает анализатор с форматом JSONL и удаляет каталог после завершения. Диагностика относится ко всем извлечённым модулям, координаты анализатора начинаются с 0. Контекст полной информационной базы отсутствует. Для большого каталога сначала отберите кандидатов встроенным анализатором.


## Установка для других клиентов

Для установки через Cargo нужны актуальный Rust stable и компилятор C для статической zlib. В Windows подойдёт Visual Studio Build Tools с рабочей нагрузкой C++. Выберите один источник установки.

```sh
# crates.io
cargo install cf-unwrapper-mcp --locked
# GitHub
cargo install --git https://github.com/JohanSWE24/cf-unwrapper-mcp --locked
# Из локального репозитория
cargo install --path . --locked
```

Проверьте установку командой `cf-unwrapper-mcp --version`.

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

| Инструмент | Назначение | Пример аргументов |
|---|---|---|
| [analyze_bsl](docs/tools.md#analyze_bsl) | Разобрать исходный файл без unpack | `{"file_path":"/work/Demo.epf","name":"Тест"}` |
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
- Для EPF при ошибках или пропусках XML-экспорта сервер переходит в режим raw. В нём доступны отдельные записи text и module. Список объектов и форм Designer и встроенные в описания форм модули в этом режиме недоступны.
- В режиме XML для чтения и записи модуля формы указывайте путь ИмяОбработки/Forms/ИмяФормы и module_name равным Module. Для обычной формы read_form возвращает путь и размер Form.bin без XML.
- Для ERF берите ключ из objects.Raw и указывайте module_name равным text. Поддерживаются открытые UTF-8 записи text. XML форм и объектов ERF недоступен. Настоящие отчёты 1С ещё не проверены.
- Сборка не гарантирует идентичность байтов и сохранение подписей. verify проверяет разбор, не запускает код и не валидирует синтаксис BSL.
- Размер одного текста ограничен 16 МиБ. Большие контейнеры читаются в память. Общей квоты распаковки нет. Не открывайте недоверенные данные.
- [Сравнение с v8unpack-mcp](docs/comparison-v8unpack.md) описывает отличия XML и JSON. Замеров для утверждения о превосходстве скорости пока нет.

## Авторы и лицензия

Участники cf-unwrapper-mcp · [MIT](LICENSE). Спасибо [RunetX](https://github.com/RunetX/cf-unwrapper) за ядро и [sergeyfedyakov](https://github.com/sergeyfedyakov/v8unpack-mcp) за пример MCP-интерфейса. [Разработка](CONTRIBUTING.md) · [Безопасность](SECURITY.md) · [Изменения](CHANGELOG.md).
