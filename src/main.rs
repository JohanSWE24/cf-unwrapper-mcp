use cf_unwrapper_mcp::cli::Command;
use clap::Parser;
use rmcp::{transport::stdio, ServiceExt};
use std::io::{self, IsTerminal};

#[derive(Parser)]
#[command(
    version,
    about = "Анализ BSL и работа с файлами 1С. В терминале откроется диалог. Для редактора используйте mcp.",
    after_help = "Открывайте только доверенные файлы. Переменные среды — CF_UNWRAPPER_MCP_TEMP_DIR, CF_UNWRAPPER_MCP_MAX_AGE_HOURS, RUST_LOG"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<cf_unwrapper_mcp::cli::Command>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::try_parse().unwrap_or_else(|e| {
        if e.kind() == clap::error::ErrorKind::DisplayHelp {
            let mut help = e.to_string();
            for (en, ru) in [
                (
                    "Print this message or the help of the given subcommand(s)",
                    "Показать справку по команде",
                ),
                ("Usage:", "Использование"),
                ("Commands:", "Команды"),
                ("Arguments:", "Аргументы"),
                ("Options:", "Параметры"),
                (
                    "Print help or the help of the given subcommand(s)",
                    "Показать справку по команде",
                ),
                ("Print help", "Показать справку"),
                ("Print version", "Показать версию"),
                ("[default:", "[по умолчанию"),
            ] {
                help = help.replace(en, ru);
            }
            print!("{help}");
            std::process::exit(0);
        }
        e.exit()
    });
    match cli.command {
        None if io::stdin().is_terminal() && io::stdout().is_terminal() => {
            return Command::Shell {
                file: None,
                model: None,
            }
            .run()
            .await
        }
        None | Some(Command::Mcp) => {}
        Some(cmd) => return cmd.run().await,
    }
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    let service = cf_unwrapper_mcp::Server::new()?.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
