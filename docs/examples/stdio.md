# MCP stdio

В одном процессе отправляйте по одному JSON-объекту на строку. Дождитесь ответа на initialize перед отправкой уведомления. Замените путь к файлу и значение DIR в последующих вызовах.

```jsonl
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"demo","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"unpack","arguments":{"file_path":"C:\\Tools\\cf-unwrapper-mcp\\Module.epf"}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"read_module","arguments":{"dir_path":"DIR","object_path":"Demo"}}}
{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"cleanup","arguments":{"dir_path":"DIR"}}}
```
