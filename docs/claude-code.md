# Claude Code

[Установка cf-unwrapper-mcp](../README.md#установка) · [Инструменты MCP](tools.md) · [Документация Claude Code](https://code.claude.com/docs/en/mcp)

Claude Code запускает локальный процесс `cf-unwrapper-mcp mcp` и обращается к нему через stdio. Серверу не нужен отдельный API-ключ. Для работы самого Claude Code требуется настроенный клиент. Если вы используете Claude Desktop, откройте [пример JSON для Desktop](../examples/mcp_config_examples/claude_desktop.json).

## 1. Зарегистрируйте сервер

Выполните `claude --version` в PowerShell. Если команда доступна, выберите **один** вариант ниже.

**Windows, EXE из ZIP**

```powershell
claude mcp add --transport stdio --scope user cf-unwrapper -- "C:\Tools\CF-MCP\cf-unwrapper-mcp.exe" mcp
```

**Установка через Cargo, команда доступна в PATH**

```sh
claude mcp add --transport stdio --scope user cf-unwrapper -- cf-unwrapper-mcp mcp
```

С параметром `--scope user` сервер доступен вам во всех проектах. Для одного проекта откройте его каталог и замените `--scope user` на `--scope local`. Путь к EXE останется в ваших личных настройках.

## 2. Проверьте соединение

```powershell
claude mcp get cf-unwrapper
```

Проверьте три поля — `Status: Connected`, `Type: stdio` и `Args: mcp`. Затем запустите `claude` в рабочей папке. Внутри Claude Code откройте `/mcp` и выберите `cf-unwrapper`.

## 3. Прочитайте учебный файл

В Windows-архиве есть `Module.epf`. Для установки через Cargo можно взять [тот же файл из репозитория](https://github.com/JohanSWE24/cf-unwrapper-mcp/raw/refs/heads/main/tests/fixtures/Module.epf) и указать его абсолютный путь в запросе.

> Используй инструмент analyze_bsl сервера cf-unwrapper для C:\Tools\CF-MCP\Module.epf. Передай exports=true. Выведи имя модуля, имя метода и строку объявления. Ничего не меняй.

Ожидается одна процедура `Тест` на строке 1 в модуле `Demo.Модуль объекта`. Для проверки редактирования на копии есть [отдельный пример](../examples/basic_usage.md).

## Если подключение не работает

- **Команда не найдена.** Проверьте путь через `Test-Path 'C:\Tools\CF-MCP\cf-unwrapper-mcp.exe'` или `Get-Command cf-unwrapper-mcp`. Если Claude Code не видит PATH, зарегистрируйте абсолютный путь.
- **Сервер уже существует.** Выполните `claude mcp get cf-unwrapper` и проверьте область настройки. Для замены записи удалите её в той же области и повторите шаг 1.
- **Статус Connected, но файл не читается.** Проверьте, что процесс может открыть файл по указанному пути. При работе в WSL используйте путь, доступный самому серверу.

## Удаление подключения

```powershell
claude mcp remove --scope user cf-unwrapper
```

Для локальной записи используйте `--scope local`. Удаление настройки сохраняет EXE и файлы 1С.
