//! One-shot commands share the MCP tool implementations and temporary sessions.
use crate::{server::*, session::State, tools};
use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum Command {
    /// Check container structure without executing BSL
    Verify { file: PathBuf },
    /// List Designer objects or raw record paths
    List { file: PathBuf },
    /// List the forms of a Designer object
    Forms { file: PathBuf, object: String },
    /// Print plain BSL for an object, object/Forms/name or raw path
    Read {
        file: PathBuf,
        object: String,
        #[arg(long)]
        module: Option<String>,
    },
    /// Find a literal string in open modules and XML
    Search {
        file: PathBuf,
        query: String,
        #[arg(long)]
        case_sensitive: bool,
    },
}

impl Command {
    pub fn run(self) -> anyhow::Result<()> {
        use Command::*;
        let s = State::new()?;
        let path = match &self {
            Verify { file }
            | List { file }
            | Forms { file, .. }
            | Read { file, .. }
            | Search { file, .. } => file,
        };
        anyhow::ensure!(!path.is_symlink(), "expected a non-link file");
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
                    "raw mode has no Designer forms, use list"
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
            Verify { .. } => unreachable!(),
        };
        result["format"] = session["format"].clone();
        result["fallback"] = session["fallback"].clone();
        println!("{result}");
        Ok(())
    }
}
