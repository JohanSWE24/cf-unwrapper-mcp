use crate::{bsl, ollama};
use anyhow::{ensure, Result};
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    prelude::*,
    widgets::{Block, Paragraph, Wrap},
};
use std::{
    io::{self, IsTerminal},
    path::{Path, PathBuf},
    sync::mpsc,
    time::Duration,
};

const HELP:&str="Откройте файл или сразу задайте вопрос на русском языке.\n\n/open Module.epf   Открыть EPF, CF, CFE или BSL\n/method Тест       Выбрать метод для вопроса и показать код\n/models            Проверить Ollama и список моделей\n/model llama3.1:8b Выбрать установленную модель\n/clear             Убрать файл и код из вопроса\n/help              Показать команды\n/exit              Вернуться в терминал\n\nВ Ollama передаются только вопрос и выбранный метод. Каждый вопрос независим.";

pub(crate) fn inspect(path: &Path, name: Option<&str>) -> Result<(String, Option<String>)> {
    ensure!(bsl::supported(path), "Укажите EPF, CF, CFE или BSL");
    let report = bsl::analyze(
        path,
        &bsl::load(path)?,
        &bsl::Options {
            name: name.map(String::from),
            source: name.is_some(),
            ..Default::default()
        },
        None,
    )?;
    let mut summary = format!(
        "Модули {}   Методы {}   Ошибки разбора {}   Пропуски {}\n",
        report["module_count"],
        report["matched"],
        report["parse_errors"],
        report["skipped"].as_array().map_or(0, Vec::len)
    );
    let mut hits = Vec::new();
    for module in report["modules"].as_array().into_iter().flatten() {
        for method in module["methods"].as_array().into_iter().flatten() {
            let key = method["name"].as_str().unwrap_or_default();
            if hits.len() < 60 {
                summary.push_str(&format!(
                    "\n{key}   ·   {}   ·   строка {}",
                    module["module"].as_str().unwrap_or_default(),
                    method["line"]
                ));
            }
            hits.push((key, method));
        }
    }
    if hits.len() > 60 {
        summary.push_str("\nПоказаны первые 60. Уточните имя через /method");
    }
    if let Some(query) = name {
        ensure!(!query.trim().is_empty(), "Укажите имя метода");
        let query = query.to_lowercase();
        let exact: Vec<_> = hits
            .iter()
            .filter(|(k, _)| k.to_lowercase() == query)
            .collect();
        let one = if exact.len() == 1 {
            Some(exact[0])
        } else if hits.len() == 1 {
            hits.first()
        } else {
            None
        };
        if let Some((_, method)) = one {
            if let Some(code) = method["source"].as_str() {
                ensure!(
                    code.chars().count() <= 6000,
                    "Метод длиннее 6000 символов. Выберите более короткий метод"
                );
                return Ok((
                    format!("Метод выбран. Введите вопрос.\n\n{code}"),
                    Some(code.into()),
                ));
            }
        }
        summary.push_str("\nНужен один метод. Код не выбран.");
    }
    Ok((summary, None))
}

struct Screen {
    model: String,
    status: String,
    body: String,
    input: String,
    scroll: u16,
    file: Option<PathBuf>,
    code: Option<String>,
    busy: bool,
}
impl Screen {
    fn new(model: Option<String>) -> Self {
        Self {
            model: model.unwrap_or_else(|| ollama::DEFAULT.into()),
            status: "Проверка Ollama…".into(),
            body: HELP.into(),
            input: String::new(),
            scroll: 0,
            file: None,
            code: None,
            busy: false,
        }
    }
    fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        if area.height < 9 || area.width < 32 {
            f.render_widget(Paragraph::new("Увеличьте окно до 32 × 9"), area);
            return;
        }
        let tall = area.height >= 21 && area.width >= 54;
        let [header, status, context, body, input, footer] = Layout::vertical([
            Constraint::Length(if tall { 5 } else { 1 }),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .areas(area);
        let title = format!("cf-unwrapper-mcp   v{}", env!("CARGO_PKG_VERSION"));
        if tall {
            let [logo, info] =
                Layout::horizontal([Constraint::Length(16), Constraint::Min(1)]).areas(header);
            f.render_widget(
                Paragraph::new(vec![
                    Line::from("  ▄████  █████".cyan()),
                    "  ██     ██▄▄ ".cyan().into(),
                    "  ██     ██▀▀ ".magenta().into(),
                    "  ▀████  ██   ".magenta().into(),
                ]),
                logo,
            );
            f.render_widget(
                Paragraph::new(vec![
                    Line::default(),
                    title.bold().cyan().into(),
                    "Анализ кода 1С  /  BSL".into(),
                ]),
                info,
            );
        } else {
            f.render_widget(Paragraph::new(title).bold().cyan(), header)
        }
        f.render_widget(
            Paragraph::new(format!(" {}  ·  {}", self.model, self.status)).yellow(),
            status,
        );
        let label = self
            .file
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy())
            .unwrap_or("Без файла".into());
        f.render_widget(
            Paragraph::new(format!(
                " {}  ·  {}",
                label,
                if self.code.is_some() {
                    "метод приложен"
                } else {
                    "без кода"
                }
            ))
            .cyan(),
            context,
        );
        let text = Paragraph::new(self.body.as_str()).wrap(Wrap { trim: false });
        let max = text
            .line_count(body.width)
            .saturating_sub(body.height as usize)
            .min(u16::MAX as usize) as u16;
        self.scroll = self.scroll.min(max);
        f.render_widget(text.scroll((self.scroll, 0)), body);
        let width = unicode_width::UnicodeWidthStr::width(self.input.as_str()) as u16;
        let offset = width.saturating_sub(input.width - 5);
        f.render_widget(
            Paragraph::new(format!("> {}", self.input))
                .scroll((0, offset))
                .block(
                    Block::bordered()
                        .border_style(Style::new().cyan())
                        .title(if self.busy {
                            " Обработка… "
                        } else {
                            " Вопрос или /help "
                        }),
                ),
            input,
        );
        f.set_cursor_position((input.x + 3 + width - offset, input.y + 1));
        f.render_widget(
            Paragraph::new(" Enter отправить   ↑ ↓ история   PgUp PgDn прокрутка   Esc выход")
                .dark_gray(),
            footer,
        );
    }
}
enum Update {
    Models(Result<Vec<String>>, bool),
    Content(Result<(String, Option<String>)>),
}
fn check(tx: mpsc::Sender<Update>, show: bool) {
    tokio::spawn(async move {
        let _ = tx.send(Update::Models(ollama::models().await, show));
    });
}
fn load(s: &mut Screen, tx: mpsc::Sender<Update>, name: Option<String>) {
    s.code = None;
    let Some(file) = s.file.clone() else {
        s.body = "Сначала откройте файл через /open".into();
        return;
    };
    s.busy = true;
    tokio::task::spawn_blocking(move || {
        let _ = tx.send(Update::Content(inspect(&file, name.as_deref())));
    });
}
pub fn run(file: Option<PathBuf>, model: Option<String>) -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal(),
        "Для shell нужен интерактивный терминал"
    );
    let mut s = Screen::new(model);
    let (tx, rx) = mpsc::channel();
    check(tx.clone(), false);
    if file.is_some() {
        s.file = file;
        load(&mut s, tx.clone(), None);
    }
    let mut history: Vec<String> = vec![];
    let mut index: usize = 0;
    let mut dirty = true;
    ratatui::run(|terminal| -> Result<()> {
        loop {
            for update in rx.try_iter() {
                dirty = true;
                match update {
                    Update::Models(result, show) => {
                        if show {
                            s.busy = false;
                        }
                        match result {
                            Ok(names) => {
                                s.status = if names.contains(&s.model) {
                                    "Ollama подключена".into()
                                } else {
                                    "Нет модели · /models".into()
                                };
                                if show {
                                    s.body = if names.is_empty() {
                                        "Установите модель через ollama pull llama3.1:8b".into()
                                    } else {
                                        format!("Выбор через /model\n\n{}", names.join("\n"))
                                    };
                                }
                            }
                            Err(_) => {
                                s.status = "Запустите ollama serve".into();
                                if show {
                                    s.body = s.status.clone();
                                }
                            }
                        }
                    }
                    Update::Content(result) => {
                        s.busy = false;
                        s.scroll = 0;
                        match result {
                            Ok((body, code)) => {
                                s.body = body;
                                s.code = code;
                            }
                            Err(e) => s.body = format!("{e:#}"),
                        }
                    }
                }
            }
            if dirty {
                terminal.draw(|f| s.draw(f))?;
                dirty = false;
            }
            if !event::poll(Duration::from_millis(120))? {
                continue;
            }
            dirty = true;
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind == KeyEventKind::Release {
                continue;
            }
            let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
            match key.code {
                KeyCode::Esc => break,
                KeyCode::Char('c') if ctrl => break,
                KeyCode::PageUp => s.scroll = s.scroll.saturating_sub(5),
                KeyCode::PageDown => s.scroll = s.scroll.saturating_add(5),
                KeyCode::Up => {
                    index = index.saturating_sub(1);
                    s.input = history.get(index).cloned().unwrap_or_default();
                }
                KeyCode::Down => {
                    index = (index + 1).min(history.len());
                    s.input = history.get(index).cloned().unwrap_or_default();
                }
                KeyCode::Backspace => {
                    s.input.pop();
                }
                KeyCode::Char(c) if !ctrl && !c.is_control() && s.input.len() < 8192 => {
                    s.input.push(c)
                }
                KeyCode::Enter if !s.busy => {
                    let line = std::mem::take(&mut s.input).trim().to_owned();
                    if line.is_empty() {
                        continue;
                    }
                    if history.len() == 50 {
                        history.remove(0);
                    }
                    history.push(line.clone());
                    index = history.len();
                    s.scroll = 0;
                    let (cmd, arg) = line.split_once(' ').unwrap_or((&line, ""));
                    let arg = arg.trim().trim_matches(['"', '\'']);
                    match cmd {
                        "/exit" => break,
                        "/help" => s.body = HELP.into(),
                        "/clear" => {
                            s.file = None;
                            s.code = None;
                            s.body = HELP.into();
                            history.clear();
                            index = 0;
                        }
                        "/open" => {
                            s.file = Some(arg.into());
                            load(&mut s, tx.clone(), None)
                        }
                        "/method" => load(&mut s, tx.clone(), Some(arg.into())),
                        "/models" => {
                            s.busy = true;
                            check(tx.clone(), true)
                        }
                        "/model" if !arg.is_empty() => {
                            s.model = arg.into();
                            s.status = "Проверка Ollama…".into();
                            s.busy = true;
                            check(tx.clone(), true)
                        }
                        _ if cmd.starts_with('/') => {
                            s.body = "Проверьте команду и аргументы через /help".into()
                        }
                        _ => {
                            let model = s.model.clone();
                            let code = s.code.clone();
                            let sender = tx.clone();
                            s.busy = true;
                            tokio::spawn(async move {
                                let result = ollama::ask(&model, &line, code.as_deref())
                                    .await
                                    .map(|answer| (format!("› {line}\n\n{answer}"), code));
                                let _ = sender.send(Update::Content(result));
                            });
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screens() {
        for (w, h) in [(1, 1), (32, 9), (80, 25)] {
            let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
            let mut s = Screen::new(None);
            s.input = "Тест".repeat(50);
            terminal.draw(|f| s.draw(f)).unwrap();
            if w >= 32 {
                assert!(terminal.backend().to_string().contains("cf-unwrapper-mcp"));
            }
        }
    }
    #[test]
    fn explicit_selection() {
        let path = Path::new("tests/fixtures/Module.epf");
        assert!(inspect(path, None).unwrap().1.is_none());
        assert!(inspect(path, Some("ТЕСТ"))
            .unwrap()
            .1
            .unwrap()
            .contains("Процедура"));
        assert!(inspect(path, Some("Missing")).unwrap().1.is_none());
    }
}
