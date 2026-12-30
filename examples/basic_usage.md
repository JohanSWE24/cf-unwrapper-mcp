# Первая правка / First edit

В исходниках используйте tests/fixtures/Module.epf. В Windows-архиве он находится рядом с EXE. Передайте помощнику следующий запрос, заменив пути.

> Открой C:\Tools\cf-unwrapper-mcp\Module.epf через unpack. Найди Demo через list_objects. Прочитай ObjectModule целиком. Добавь первой строкой комментарий // Проверка MCP и сохрани полный текст через write_module. Собери новый C:\Tools\cf-unwrapper-mcp\Result.epf через repack. Проверь его через verify, повторно распакуй и найди комментарий. Удали обе временные сессии по их dir_path.

Ожидаемый результат — исходник остался без изменений, в новом файле есть комментарий и процедура Тест. Если выходной путь занят, выберите новое имя. При ошибке сборки оставьте сессию до выяснения причины.

For a read-only check, unpack the sample, list objects, read Demo's ObjectModule and clean up its session. See [the RPC example](../docs/examples/stdio.md).
