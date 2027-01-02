use crate::{batch, bsl, server::*, session::State, tools};
use clap::{Args, Subcommand};
use std::path::PathBuf;
#[derive(Args)]
pub struct Filter {
    /// Часть имени процедуры или функции без учёта регистра
    #[arg(long)]
    name: Option<String>,
    /// Включить код найденных методов в отчёт вместе с --name
    #[arg(long, requires = "name")]
    source: bool,
    /// Только экспортные методы
    #[arg(long)]
    exports: bool,
    /// Только список модулей без разбора методов
    #[arg(long,conflicts_with_all=["name","exports"])]
    modules_only: bool,
}
impl Filter {
    fn options(self) -> bsl::Options {
        bsl::Options {
            name: self.name,
            source: self.source,
            exports: self.exports,
            modules_only: self.modules_only,
        }
    }
}
#[derive(Subcommand)]
pub enum Command {
    /// Открыть интерактивный терминал с поддержкой Ollama
    Shell {
        /// Файл 1С или BSL
        file: Option<PathBuf>,
        /// Установленная модель Ollama
        #[arg(long)]
        model: Option<String>,
    },
    /// Задать вопрос локальной модели, при необходимости приложить один метод
    Ask {
        /// Текст вопроса
        question: String,
        /// Файл 1С или BSL
        #[arg(long, requires = "method")]
        file: Option<PathBuf>,
        /// Имя процедуры или функции
        #[arg(long, requires = "file")]
        method: Option<String>,
        /// Установленная модель Ollama
        #[arg(long,default_value=crate::ollama::DEFAULT)]
        model: String,
    },
    /// Запустить MCP-сервер через stdio
    Mcp,
    /// Проверить структуру контейнера без выполнения кода
    Verify { file: PathBuf },
    /// Показать объекты или пути записей RAW
    List { file: PathBuf },
    /// Показать формы объекта
    Forms { file: PathBuf, object: String },
    /// Вывести текст модуля объекта, формы или записи RAW
    Read {
        file: PathBuf,
        object: String,
        /// Имя модуля
        #[arg(long)]
        module: Option<String>,
    },
    /// Найти строку в открытых модулях и XML
    Search {
        file: PathBuf,
        query: String,
        /// Учитывать регистр
        #[arg(long)]
        case_sensitive: bool,
    },
    /// Найти процедуры и функции в EPF, CF, CFE или BSL
    #[command(alias = "procedures")]
    Analyze {
        file: PathBuf,
        #[command(flatten)]
        filter: Filter,
        /// Путь к доверенному bsl-analyzer-app для расширенной диагностики
        #[arg(long)]
        analyzer: Option<PathBuf>,
    },
    /// Проверить файлы в каталоге или ZIP и создать отчёт JSONL
    Batch {
        folder: PathBuf,
        /// Путь к доверенному bsl-analyzer-app для диагностики каждого файла
        #[arg(long)]
        analyzer: Option<PathBuf>,
        #[command(flatten)]
        filter: Filter,
        /// Число рабочих потоков от 1 до 16
        #[arg(short, long, default_value_t = 2)]
        jobs: usize,
        /// Новый файл отчёта UTF-8. По умолчанию вывод в терминал
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Часть имени файла без учёта регистра. Можно указать несколько раз
        #[arg(long)]
        include: Vec<String>,
    },
}
impl Command {
    pub async fn run(self) -> anyhow::Result<()> {
        use Command::*;
        match self {
            Shell { file, model } => return crate::tui::run(file, model),
            Ask {
                question,
                file,
                method,
                model,
            } => {
                let code = match (file, method) {
                    (Some(path), Some(name)) => Some(
                        crate::tui::inspect(&path, Some(&name))?
                            .1
                            .ok_or_else(|| anyhow::anyhow!("Уточните имя. Требуется один метод"))?,
                    ),
                    (None, None) => None,
                    _ => anyhow::bail!("Укажите --file и --method вместе"),
                };
                println!(
                    "{}",
                    crate::ollama::ask(&model, &question, code.as_deref()).await?
                );
                return Ok(());
            }
            Mcp => anyhow::bail!("Запустите сервер через точку входа CLI"),
            Analyze {
                file,
                filter,
                analyzer,
            } => {
                let data = bsl::load(&file)?;
                let report = bsl::analyze(
                    &file.canonicalize()?,
                    &data,
                    &filter.options(),
                    analyzer.as_deref(),
                )?;
                println!("{report}");
                return Ok(());
            }
            Batch {
                folder,
                analyzer,
                filter,
                jobs,
                output,
                include,
            } => {
                return batch::run(
                    &folder,
                    &filter.options(),
                    &include,
                    jobs,
                    output.as_deref(),
                    analyzer.as_deref(),
                )
            }
            _ => {}
        }
        let s = State::new()?;
        let path = match &self {
            Verify { file }
            | List { file }
            | Forms { file, .. }
            | Read { file, .. }
            | Search { file, .. } => file,
            _ => unreachable!(),
        };
        anyhow::ensure!(!path.is_symlink(), "Укажите обычный файл без ссылки");
        let file_path = path.canonicalize()?;
        if matches!(self, Verify { .. }) {
            println!("{}", tools::verify(&s, VerifyArgs { file_path })?);
            return Ok(());
        }
        let session = tools::unpack(&s, file_path)?;
        let dir_path: PathBuf = serde_json::from_value(session["dir_path"].clone())?;
        let mut result = match self {
            List { .. } => tools::list_objects(&s, ListObjectsArgs { dir_path })?,
            Forms { object, .. } => {
                anyhow::ensure!(
                    session["format"] == "xml",
                    "Формы Designer недоступны в RAW. Используйте команду analyze"
                );
                tools::list_forms(
                    &s,
                    ListFormsArgs {
                        dir_path,
                        object_path: object,
                    },
                )?
            }
            Read { object, module, .. } => {
                let v = tools::read_module(
                    &s,
                    ReadModuleArgs {
                        dir_path,
                        object_path: object,
                        module_name: module,
                        ranges: None,
                    },
                )?;
                use std::io::Write;
                std::io::stdout()
                    .lock()
                    .write_all(v["content"].as_str().unwrap_or_default().as_bytes())?;
                return Ok(());
            }
            Search {
                query,
                case_sensitive,
                ..
            } => tools::search(
                &s,
                SearchArgs {
                    dir_path,
                    query,
                    case_sensitive: Some(case_sensitive),
                },
            )?,
            _ => unreachable!(),
        };
        result["format"] = session["format"].clone();
        result["fallback"] = session["fallback"].clone();
        println!("{result}");
        Ok(())
    }
}
