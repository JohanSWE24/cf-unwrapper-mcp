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
    /// Проверить структуру контейнера без выполнения кода
    #[command(visible_alias = "проверить")]
    Verify { file: PathBuf },
    /// Показать объекты или пути записей RAW
    #[command(visible_alias = "список")]
    List { file: PathBuf },
    /// Показать формы объекта
    #[command(visible_alias = "формы")]
    Forms { file: PathBuf, object: String },
    /// Вывести текст модуля объекта, формы или записи RAW
    #[command(visible_alias = "читать")]
    Read {
        file: PathBuf,
        object: String,
        /// Имя модуля
        #[arg(long)]
        module: Option<String>,
    },
    /// Найти строку в открытых модулях и XML
    #[command(visible_alias = "поиск")]
    Search {
        file: PathBuf,
        query: String,
        /// Учитывать регистр
        #[arg(long)]
        case_sensitive: bool,
    },
    /// Разобрать модули, процедуры и функции EPF, CF, CFE или BSL
    #[command(visible_aliases=["анализ","procedures"])]
    Analyze {
        file: PathBuf,
        #[command(flatten)]
        filter: Filter,
        /// Путь к доверенному bsl-analyzer-app для расширенной диагностики
        #[arg(long)]
        analyzer: Option<PathBuf>,
    },
    /// Обработать каталог или ZIP и записать отчёт JSONL
    #[command(visible_alias = "пакет")]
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
        /// Отбирать по именам ВнешниеФункции_Клиент, ВФК и Робот
        #[arg(long)]
        vfk: bool,
    },
}
impl Command {
    pub fn run(self) -> anyhow::Result<()> {
        use Command::*;
        match self {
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
                vfk,
            } => {
                return batch::run(
                    &folder,
                    &filter.options(),
                    vfk,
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
                    "Формы Designer недоступны в RAW. Используйте анализ"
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
