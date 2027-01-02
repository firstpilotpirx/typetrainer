//! `typetrainer` entry point: reads the command line, builds the components and runs one command.

#![forbid(unsafe_code)]

use std::borrow::Cow;
use std::future::Future;
use std::io::{self, IsTerminal as _, stderr, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use launcher::LauncherConfig;
use rust_embed::RustEmbed;
use tokio::signal::unix::{SignalKind, signal};
use typing::{StatsRequest, TypingConfig};

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The name of the permanent run in the system; the end-to-end tests give their runs others.
const SERVICE_NAME: &str = "typetrainer";
const SERVICE_NAME_VARIABLE: &str = "TYPETRAINER_SERVICE_NAME";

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
    /// Print the statistics of a period as JSON; needs no running trainer and changes no file.
    Stats {
        #[command(flatten)]
        request: StatsRequest,
        /// Read the settings from this file only.
        #[arg(long, value_name = "FILE")]
        config: Option<PathBuf>,
    },
    /// Let the trainer run all the time, without a terminal; macOS only.
    Service {
        #[command(subcommand)]
        command: ServiceCommand,
    },
}

#[derive(Debug, Clone, Copy, Subcommand)]
enum ServiceCommand {
    /// Run this version now, after every login and after a crash.
    On,
    /// End the permanent run; the journal and the settings stay.
    Off,
    /// Show the version, the link and the last failed update.
    Status,
    /// Replace the running version by this one, after the test under way.
    Update,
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

fn typing(words_file: Option<&Path>, journal_folder: &Path) -> TypingConfig {
    TypingConfig {
        words_file: words_file.map(PathBuf::from),
        journal_folder: journal_folder.to_path_buf(),
    }
}

async fn serve(launcher: &LauncherConfig, config: Option<PathBuf>) -> io::Result<u8> {
    let command = launcher.serve_command(VERSION, config);
    let code = command
        .run(
            async |settings| {
                let calls = typing(settings.words_file(), settings.journal_folder())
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

async fn stats(launcher: &LauncherConfig, request: &StatsRequest, config: Option<&Path>) -> u8 {
    let settings = match launcher.load_settings_command().run(config, &mut stderr()) {
        Ok(settings) => settings,
        Err(code) => return code,
    };
    let typing = typing(settings.words_file(), settings.journal_folder());
    match print_statistics(typing, request).await {
        Ok(()) => 0,
        Err(reason) => launcher.failed(&reason, &mut stderr()),
    }
}

async fn print_statistics(typing: TypingConfig, request: &StatsRequest) -> Result<(), String> {
    let command = typing
        .stats_command()
        .await
        .map_err(|error| error.to_string())?;
    command
        .run(request, &mut stdout())
        .map_err(|error| error.to_string())
}

async fn service(launcher: &LauncherConfig, command: ServiceCommand) -> io::Result<u8> {
    let name = std::env::var(SERVICE_NAME_VARIABLE).unwrap_or_else(|_| SERVICE_NAME.to_owned());
    let ports = launcher.permanent_run_ports(&name, std::env::current_exe()?);
    let (mut out, mut err) = (stdout(), stderr());
    let code = match command {
        ServiceCommand::On => {
            let command = launcher.turn_on_command(VERSION, &ports);
            command.run(&mut out, &mut err).await
        }
        ServiceCommand::Off => {
            let command = launcher.turn_off_command(VERSION, &ports);
            command.run(&mut out, &mut err).await
        }
        ServiceCommand::Status => {
            let command = launcher.show_permanent_run_command(VERSION, &ports);
            command.run(&mut out, &mut err).await
        }
        ServiceCommand::Update => {
            let command = launcher.update_permanent_run_command(VERSION, &ports);
            command.run(&mut out, &mut err).await
        }
    };
    Ok(code)
}

impl Command {
    /// Runs the command and gives its exit code.
    async fn run(self, launcher: &LauncherConfig) -> io::Result<u8> {
        match self {
            Self::Serve { config } => serve(launcher, config).await,
            Self::Stats { request, config } => {
                Ok(stats(launcher, &request, config.as_deref()).await)
            }
            Self::Service { command } => service(launcher, command).await,
        }
    }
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
    cli.command.run(&launcher).await.map(ExitCode::from)
}
