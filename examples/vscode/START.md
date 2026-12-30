# 1С в VS Code · Windows x64

1. Распакуйте весь архив. В VS Code откройте через File → Open Folder папку с этим документом, Module.epf и EXE. Для запуска сервера используйте локальное окно Windows.
2. Откройте .vscode/mcp.json. Если над сервером доступна кнопка Start, нажмите её и проверьте путь перед подтверждением.
3. Откройте чат Copilot с инструментами и отправьте запрос ниже. Проверьте в истории вызов read_module и его ответ.

> Через cf-unwrapper распакуй Module.epf из открытой папки, передав абсолютный путь. Покажи список объектов и прочитай ObjectModule объекта Demo. Верни имя процедуры. Не меняй файлы. Удали только созданную сессию через cleanup.

Ожидается процедура Тест. Если клиент не видит сервер, выполните Ctrl+Shift+P → MCP: Add Server → Command (stdio) и выберите полный путь к cf-unwrapper-mcp.exe. Имя сервера — cf-unwrapper. Не добавляйте повторно уже работающий сервер.

## Локальная диагностика

Откройте терминал PowerShell в этой папке. Выполните команды ниже. Первая сверяет EXE со списком из архива, вторая проверяет версию, третья запрашивает список инструментов через stdio.

```powershell
(Get-FileHash .\cf-unwrapper-mcp.exe).Hash -eq (Get-Content .\SHA256SUMS.txt).Split(' ')[0]
.\cf-unwrapper-mcp.exe --version
@(
 '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"check","version":"1"}}}'
 '{"jsonrpc":"2.0","method":"notifications/initialized"}'
 '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}'
) | .\cf-unwrapper-mcp.exe | ForEach-Object { $r = $_ | ConvertFrom-Json; if ($r.id -eq 2) { $r.result.tools.Count } }
```

Ожидаемые результаты — True, версия 0.1.0 и число 15. При запуске без параметров сервер ждёт команды по stdin. Для выхода используйте Ctrl+C.

Работайте с доверенными копиями. Подключённый клиент может отправлять код модели. Не используйте документы клиентов без разрешения. Для реальных ERF поддержка экспериментальная.
