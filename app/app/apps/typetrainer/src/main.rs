//! `typetrainer` entry point: reads the command line, builds the components and runs one command.

#![forbid(unsafe_code)]

use clap::Parser;

/// A local touch-typing trainer.
#[derive(Debug, Parser)]
#[command(name = "typetrainer", version)]
struct Cli {}

fn main() {
    let Cli {} = Cli::parse();
}
