# Архитектура / Architecture


## Анализ BSL

Команды analyze и batch и MCP-инструмент analyze_bsl читают исходные данные через Config::module_entries и Config::module_text независимо от сессии Designer. Tree-sitter разбирает каждый открытый модуль. Отчёт содержит имена и позиции методов, а исходный текст включается только по явному запросу с фильтром. Batch ограничивает число потоков, обходит файлы без перехода по ссылкам и сериализует записи JSONL под общей блокировкой. Внешний bsl-analyzer-app доступен только из CLI по явному пути.

## Жизненный цикл

Клиент запускает один процесс. rmcp 3 принимает JSON-RPC по stdio. stdout зарезервирован для протокола. Разбор аргументов выполняется до обращения к рабочему каталогу. Основные операции проходят через spawn_blocking и общий семафор на две задачи. Ожидание клиента не удерживает блокировку реестра.

1. unpack создаёт TempDir с UUID и блокирует файл .lease. Config::open читает конфигурацию. xml::export создаёт выгрузку. После успешного экспорта реестр получает сессию. При ошибке TempDir освобождается.
2. list_objects возвращает относительные ключи. Для Demo модуль лежит в Demo/Ext/ObjectModule.bsl. Для Configuration используется общий Ext. Сервер работает с текстом UTF-8. write_module нормализует переводы строк по исходнику и сохраняет BOM, если он присутствовал. Временный файл записывается рядом с целевым.
3. repack вызывает xml::imp::import и xml::imp::cf для каталога CF/CFE либо корневого файла EPF. При refused, skipped или ошибке повторного открытия публикация результата отменяется. persist_noclobber защищает существующий файл.
4. cleanup проверяет владение сессией. Пока операция держит Arc, удаление возвращает busy. RwLock разделяет читателей и писателя. При нормальном завершении процесса удаляются оставшиеся TempDir. При следующем запуске можно включить очистку по возрасту файла .lease.

## Форматы

XML сохраняет структуру каталогов Designer, отделяет BSL и подходит для текстового сравнения. JSON используется на границе MCP. Экспорт и импорт могут нормализовать служебные поля. Проверяйте смысловые изменения и держите оригинал. Для ERF вызовы unpack_file и pack_dir используют манифесты .cfkit, доступ к модулям ограничен обнаруженными файлами text. Не меняйте манифесты вручную.

## Jobs and resource model

Each process owns its sessions. Async export returns a UUID immediately. Poll job_status for running, done or failed. At most eight jobs remain pending. The server retains up to 128 job records and may evict a finished record. A completed job can reference a session already removed by cleanup. The process does not persist jobs or provide cancellation.

The adapter loads whole containers and may hold two files in memory for comparison. File text reads have a 16 MiB limit. Thread limits are not memory limits. For large inputs measure peak memory, disk use and elapsed time on representative private copies. Validate logical equality after reopening before comparing timings.
