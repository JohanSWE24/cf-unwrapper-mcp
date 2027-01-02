# Codex

[Установка cf-unwrapper-mcp](../README.md#установка) · [Инструменты MCP](tools.md) · [Документация Codex](https://developers.openai.com/codex/mcp/)

Инструкция для локального Codex CLI. Сервер работает через stdio в среде, где его запускает Codex. Для Windows-команд ниже используйте PowerShell и установленный `codex`. Проверьте клиент командой `codex --version`.

## 1. Добавьте сервер

Выберите **один** способ регистрации.

**Windows, EXE из ZIP**

```powershell
codex mcp add cf-unwrapper -- "C:\Tools\CF-MCP\cf-unwrapper-mcp.exe" mcp
```

**Установка через Cargo, команда доступна в PATH**

```sh
codex mcp add cf-unwrapper -- cf-unwrapper-mcp mcp
```

**Вручную через config.toml**

Вместо команды `add` можно добавить раздел в пользовательский файл `~/.codex/config.toml`. В PowerShell стандартный путь — `$HOME\.codex\config.toml`. Если задана переменная `CODEX_HOME`, используйте файл из этого каталога.

```toml
[mcp_servers.cf-unwrapper]
command = 'C:\Tools\CF-MCP\cf-unwrapper-mcp.exe'
args = ["mcp"]
```

Одинарные кавычки TOML сохраняют обратные слеши. Если раздел уже есть, обновите его на месте. После установки через Cargo можно указать `command = "cf-unwrapper-mcp"`.

## 2. Проверьте регистрацию и запуск

```powershell
codex mcp list
codex mcp get cf-unwrapper
```

В настройках должны быть видны `enabled: true`, `transport: stdio` и `args: mcp`. Для проверки запуска откройте новую сессию командой `codex`, введите `/mcp` и найдите `cf-unwrapper`. В версии 0.2.0 сервер предоставляет 16 инструментов.

## 3. Проверьте чтение

Откройте Codex в папке с учебным файлом из ZIP или [скачайте Module.epf](https://github.com/JohanSWE24/cf-unwrapper-mcp/raw/refs/heads/main/tests/fixtures/Module.epf). Укажите фактический абсолютный путь.

> Вызови analyze_bsl через cf-unwrapper для C:\Tools\CF-MCP\Module.epf с name="Тест" и source=true. Покажи найденный код и номер строки. Не записывай изменения.

Ожидается экспортная процедура `Тест` на строке 1. Вызов должен быть виден в сеансе Codex. Если клиент предлагает выполнить команду в оболочке, проверьте список инструментов через `/mcp`.

## Если подключение не работает

- **В списке есть запись, а инструментов нет.** Проверьте путь к EXE и аргумент `mcp`. Команда `shell` открывает интерактивный экран и для stdio не подходит.
- **Codex работает в WSL.** Удобнее установить утилиту через Cargo внутри WSL и передавать пути вида `/mnt/c/Tools/CF-MCP/Module.epf`. Если запущен Windows EXE, ему нужен Windows-путь.
- **Используется удалённая среда.** EXE и файлы на вашем компьютере должны быть доступны процессу сервера. Настройка локального CLI сама по себе не передаёт их удалённому агенту.

## Удаление подключения

```powershell
codex mcp remove cf-unwrapper
```

При ручной настройке можно удалить только раздел `[mcp_servers.cf-unwrapper]` со связанными параметрами.
