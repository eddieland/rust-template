//! The `rust-template` command line.

use std::process::ExitCode;

use clap::Parser;

/// Greets someone by name.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// Who to greet.
    name: String,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match rust_template::greet(&cli.name) {
        Ok(greeting) => {
            println!("{greeting}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
