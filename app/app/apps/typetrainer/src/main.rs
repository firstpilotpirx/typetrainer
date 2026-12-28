//! `typetrainer` entry point: reads the command line, builds the components and runs one command.

#![forbid(unsafe_code)]

use std::borrow::Cow;
use std::future::Future;
use std::io::{self, IsTerminal as _, stderr, stdout};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use launcher::LauncherConfig;
use rust_embed::RustEmbed;
use tokio::signal::unix::{SignalKind, signal};
use typing::TypingConfig;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The built page: its scripts, styles and fonts. A test build works without it.
#[derive(Debug, RustEmbed)]
#[folder = "../../../../frontend/frontend/dist"]
#[allow_missing = true]
struct PageFiles;

/// A local touch-typing trainer.
#[derive(Debug, Parser)]
#[command(name = "typetrainer", version, arg_required_else_help = true)]
struct Cli {
    /// Print without colors.
    #[arg(long, global = true)]
    no_color: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Serve the page and print its link; runs until Ctrl+C.
    Serve {
        /// Read the settings from this file only.
        #[arg(long, value_name = "FILE")]
        config: Option<PathBuf>,
    },
}

fn page(file: &str) -> Option<Cow<'static, [u8]>> {
    PageFiles::get(file).map(|found| found.data)
}

/// Ends at Ctrl+C or at the end of the user's session; a signal counts from this call on.
fn stopped() -> io::Result<impl Future<Output = ()> + Send + 'static> {
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => {}
            _ = terminate.recv() => {}
        }
    })
}

async fn serve(launcher: &LauncherConfig, config: Option<PathBuf>) -> io::Result<u8> {
    let command = launcher.serve_command(VERSION, config);
    let code = command
        .run(
            async |settings| {
                let calls = TypingConfig {
                    words_file: settings.words_file().map(PathBuf::from),
                    journal_folder: settings.journal_folder().to_path_buf(),
                }
                .build()
                .await
                .map_err(|error| error.to_string())?;
                Ok(LauncherConfig::trainer(VERSION, page, calls))
            },
            stopped()?,
            &mut stdout(),
            &mut stderr(),
        )
        .await;
    Ok(code)
}

#[tokio::main]
async fn main() -> io::Result<ExitCode> {
    let cli = Cli::parse();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let home = std::env::home_dir()
        .ok_or_else(|| io::Error::other("the home folder of the user is not known"))?;
    let terminal = stdout().is_terminal() && stderr().is_terminal();
    let launcher =
        LauncherConfig::new(home).styled(cli.no_color, terminal, |name| std::env::var(name).ok());
    let Command::Serve { config } = cli.command;
    serve(&launcher, config).await.map(ExitCode::from)
}
