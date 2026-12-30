# Инструменты / Tools

Вызовы передаются в tools/call. Ниже показаны params и structuredContent без внешней обёртки JSON-RPC. Значения путей и размеров условные, XML сокращён. Используйте dir_path из ответа текущего процесса. object_path берите из list_objects, разделитель — /. Для формы допустим путь Demo/Forms/Main. Ошибка операции возвращает isError=true и объект вида {"status":"error","message":"unknown session"}. Ошибки схемы до вызова обрабатывает rmcp и может вернуть только текст.

Examples show request parameters and structured results. Replace paths with values from the same server process. Ranges are inclusive, starting at one. Use the complete text for writes. Malformed requests may be rejected earlier by the SDK.

## analyze_bsl

С версии 0.1.2 инструмент читает оригинал без сессии и без запуска внешнего процесса. Обязателен абсолютный путь file_path к EPF, CF, CFE или BSL. Необязательные поля name (подстрока имени), exports (только экспортные), modules_only (без методов), source (код методов при непустом name). Логические флаги по умолчанию выключены. modules_only несовместим с фильтрами.

```json
{"name":"analyze_bsl","arguments":{"file_path":"/work/Module.epf","name":"Тест","exports":true}}
```

Ответ содержит path, module_count, matched, parse_errors, skipped и modules. В modules указаны module, entry, lines и при разборе methods, errors, parse_errors. Для каждого метода возвращаются kind, name, parameters, export, line и end_line. При source=true возвращается также source. Для больших файлов начинайте с modules_only или фильтра имени. Инструмент не видит несохранённых правок MCP.

## 0.1.1

В ответе unpack поле `format` принимает значения `xml` и `raw`. Для EPF значение `fallback=true` означает, что XML-экспорт оказался неполным. В режиме raw берите object_path из objects.Raw, а module_name для записи из последнего компонента пути (text или module). Доступны только отдельные открытые записи. Метаданные Designer и список форм в raw недоступны.

В XML-сессии для read_module и write_module передайте object_path вида Demo/Forms/Main и module_name равным Module. Для обычных форм read_form возвращает format=binary, path, bytes и xml=null. Поиск включает открытый BSL внутри Form.bin.

## unpack

Распаковать в новую сессию. Export a trusted 1C file to Designer XML.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "file_path": {
      "type": "string"
    }
  },
  "required": [
    "file_path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "unpack",
  "arguments": {
    "file_path": "/work/Demo.epf"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "id": "efa5461d-91e3-469e-8e95-7d279c15066a",
  "dir_path": "/tmp/session/xml",
  "source_file": "/work/Demo.epf",
  "kind": "epf",
  "created_at": "2026-12-30T12:00:00Z",
  "bytes": 3675,
  "skipped": [],
  "files": 1
}
```

**Ошибки и ограничения**

Неподдерживаемый тип, ошибка разбора или экспорта. Проверьте skipped перед правкой.

## unpack_async

Поставить распаковку в очередь. Queue an export and return a job ID.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "file_path": {
      "type": "string"
    }
  },
  "required": [
    "file_path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "unpack_async",
  "arguments": {
    "file_path": "/work/Demo.epf"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "job_id": "0253d846-f65a-475c-acfe-da1f01cb606c"
}
```

**Ошибки и ограничения**

Восемь незавершённых заданий. Ошибки разбора приходят через job_status.

## job_status

Проверить состояние задания. Poll an export job.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "job_id": {
      "type": "string"
    }
  },
  "required": [
    "job_id"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "job_status",
  "arguments": {
    "job_id": "0253d846-f65a-475c-acfe-da1f01cb606c"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "state": "done",
  "result": {
    "id": "efa5461d-91e3-469e-8e95-7d279c15066a",
    "dir_path": "/tmp/session/xml",
    "source_file": "/work/Demo.epf",
    "kind": "epf",
    "created_at": "2026-12-30T12:00:00Z",
    "bytes": 3675,
    "skipped": [],
    "files": 1
  }
}
```

**Ошибки и ограничения**

Неизвестный или вытесненный идентификатор. Пока идёт работа, state равен running. При сбое возвращаются failed и message.

## list_objects

Сгруппировать описания по каталогам. Group metadata XML by object type.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "dir_path": {
      "type": "string"
    }
  },
  "required": [
    "dir_path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "list_objects",
  "arguments": {
    "dir_path": "/tmp/session/xml"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "objects": {
    "Root": [
      "Demo"
    ]
  }
}
```

**Ошибки и ограничения**

Сессия закрыта или обнаружена ссылка. Для ERF группа Raw содержит пути к записям text.

## get_metadata

Прочитать XML объекта. Read an object descriptor as XML.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "dir_path": {
      "type": "string"
    },
    "object_path": {
      "type": "string"
    }
  },
  "required": [
    "dir_path",
    "object_path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "get_metadata",
  "arguments": {
    "dir_path": "/tmp/session/xml",
    "object_path": "Demo"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "xml": "<MetaDataObject>…</MetaDataObject>"
}
```

**Ошибки и ограничения**

Неизвестный объект или XML больше 16 МиБ.

## read_module

Прочитать BSL целиком или по строкам. Read BSL, optionally by inclusive line pairs.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "dir_path": {
      "type": "string"
    },
    "module_name": {
      "type": [
        "string",
        "null"
      ]
    },
    "object_path": {
      "type": "string"
    },
    "ranges": {
      "items": {
        "items": {
          "format": "uint",
          "minimum": 0,
          "type": "integer"
        },
        "maxItems": 2,
        "minItems": 2,
        "type": "array"
      },
      "type": [
        "array",
        "null"
      ]
    }
  },
  "required": [
    "dir_path",
    "object_path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "read_module",
  "arguments": {
    "dir_path": "/tmp/session/xml",
    "object_path": "Demo",
    "ranges": [
      [
        1,
        1
      ]
    ]
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "path": "Demo/Ext/ObjectModule.bsl",
  "content": "Процедура Тест() Экспорт"
}
```

**Ошибки и ограничения**

Неверный диапазон или отсутствует модуль. Нумерация с 1, обе границы включены. Без имени выбирается ObjectModule, иначе Module.

## write_module

Заменить весь текст модуля. Replace a BSL module or create ObjectModule.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "content": {
      "type": "string"
    },
    "dir_path": {
      "type": "string"
    },
    "module_name": {
      "type": "string"
    },
    "object_path": {
      "type": "string"
    }
  },
  "required": [
    "dir_path",
    "object_path",
    "module_name",
    "content"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "write_module",
  "arguments": {
    "dir_path": "/tmp/session/xml",
    "object_path": "Demo",
    "module_name": "ObjectModule",
    "content": "Процедура Тест() Экспорт\nКонецПроцедуры\n"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "path": "Demo/Ext/ObjectModule.bsl",
  "bytes": 79
}
```

**Ошибки и ограничения**

Имя с разделителем, текст больше 16 МиБ или неизвестный модуль. Создать с нуля можно ObjectModule. Перед записью читайте полный текст.

## list_forms

Получить имена форм. List form descriptors.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "dir_path": {
      "type": "string"
    },
    "object_path": {
      "type": "string"
    }
  },
  "required": [
    "dir_path",
    "object_path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "list_forms",
  "arguments": {
    "dir_path": "/tmp/session/xml",
    "object_path": "Demo"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "forms": [
    "Main"
  ]
}
```

**Ошибки и ограничения**

Неизвестный объект. Отсутствие форм даёт пустой массив.

## read_form

Прочитать XML управляемой формы. Read managed form XML.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "dir_path": {
      "type": "string"
    },
    "form_name": {
      "type": "string"
    },
    "object_path": {
      "type": "string"
    }
  },
  "required": [
    "dir_path",
    "object_path",
    "form_name"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "read_form",
  "arguments": {
    "dir_path": "/tmp/session/xml",
    "object_path": "Demo",
    "form_name": "Main"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "xml": "<Form>…</Form>"
}
```

**Ошибки и ограничения**

Нет Forms/Main/Ext/Form.xml. Обычная форма может не содержать XML.

## search

Найти подстроку в XML и BSL. Find literal text in BSL and XML.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "case_sensitive": {
      "type": [
        "boolean",
        "null"
      ]
    },
    "dir_path": {
      "type": "string"
    },
    "query": {
      "type": "string"
    }
  },
  "required": [
    "dir_path",
    "query"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "search",
  "arguments": {
    "dir_path": "/tmp/session/xml",
    "query": "тест",
    "case_sensitive": false
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "hits": [
    {
      "file": "Demo/Ext/ObjectModule.bsl",
      "line": 1,
      "text": "Процедура Тест() Экспорт"
    }
  ],
  "truncated": false,
  "skipped": 0
}
```

**Ошибки и ограничения**

Пустая строка. По умолчанию регистр игнорируется. До 500 совпавших строк по 500 символов, skipped считает пропуски чтения.

## diff

Сравнить содержимое двух сессий. Compare files, optionally with unified text patches.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "dir_a": {
      "type": "string"
    },
    "dir_b": {
      "type": "string"
    },
    "full": {
      "type": [
        "boolean",
        "null"
      ]
    }
  },
  "required": [
    "dir_a",
    "dir_b"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "diff",
  "arguments": {
    "dir_a": "/tmp/session/xml",
    "dir_b": "/tmp/second/xml",
    "full": true
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "changes": [
    {
      "path": "Demo/Ext/ObjectModule.bsl",
      "change": "added"
    }
  ]
}
```

**Ошибки и ограничения**

Обе сессии должны существовать. Типы added, deleted, modified. Для modified при full возможен patch в пределах общего бюджета входных текстов 1 МиБ.

## repack

Собрать и проверить новый файл. Build and verify a new file without overwriting.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "dir_path": {
      "type": "string"
    },
    "output_path": {
      "type": "string"
    }
  },
  "required": [
    "dir_path",
    "output_path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "repack",
  "arguments": {
    "dir_path": "/tmp/session/xml",
    "output_path": "/work/out.epf"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "output_path": "/work/out.epf",
  "bytes": 4349,
  "parts": 1
}
```

**Ошибки и ограничения**

Файл уже есть, расширение изменено, экспорт неполный или импорт отказал. Выберите существующий каталог вне временного корня.

## cleanup

Удалить одну сессию или все. Delete a session or explicitly all sessions.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "all": {
      "type": [
        "boolean",
        "null"
      ]
    },
    "dir_path": {
      "type": [
        "string",
        "null"
      ]
    }
  },
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "cleanup",
  "arguments": {
    "dir_path": "/tmp/session/xml"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "deleted": 1
}
```

**Ошибки и ограничения**

Укажите только dir_path или только all=true. Занятые каталоги защищены, повторите после окончания работы.

## info

Получить размер файла или сведения о сессии. Inspect a file or session.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "path": {
      "type": "string"
    }
  },
  "required": [
    "path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "info",
  "arguments": {
    "path": "/work/Demo.epf"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "path": "/work/Demo.epf",
  "kind": "epf",
  "bytes": 3675
}
```

**Ошибки и ограничения**

Неверное расширение или неизвестный каталог. Размер относится к исходному файлу.

## verify

Проверить разбор контейнера. Parse the container and metadata.

**JSON Schema**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "file_path": {
      "type": "string"
    }
  },
  "required": [
    "file_path"
  ],
  "type": "object"
}
```

**Запрос / Request**

```json
{
  "name": "verify",
  "arguments": {
    "file_path": "/work/Demo.epf"
  }
}
```

**Ответ / Result**

```json
{
  "status": "ok",
  "parts": 1,
  "bytes": 3675
}
```

**Ошибки и ограничения**

Повреждённая структура либо ошибка открытия метаданных. Для ERF проверяется только контейнер. Проверка не выполняет BSL.
