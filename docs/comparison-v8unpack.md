# Сравнение / Comparison

| Свойство | [v8unpack-mcp](https://github.com/sergeyfedyakov/v8unpack-mcp) | cf-unwrapper-mcp 0.1.0 |
|---|---|---|
| Ядро | Python v8unpack | Rust cf-unwrapper с зависимостью от zlib |
| Объекты | Описания JSON | Designer XML для CF, CFE и EPF |
| Фоновые задачи | unpack_async и repack_async | unpack_async, состояние в state |
| Внешний отчёт | Заявлена работа с ERF | Только экспериментальный доступ к записям |
| Обмен | stdio MCP | stdio MCP |
| Сравнение скорости | Нет общего замера | Нет общего замера |

Одинаковые названия операций не гарантируют совместимость параметров. Получите актуальную схему через tools/list. В этой реализации object_path задаётся относительно корня выгрузки без .xml, ranges — массив пар, а write_module заменяет весь модуль. Переносите между серверами исходный контейнер, а не каталог другой распаковки.
