use std::io;
use std::process::ExitCode;

use clap::Parser;

use logq::{Cli, Settings, run};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = Settings::from_env(|name| std::env::var(name).ok())
        .and_then(|settings| run(&cli, &settings, &mut io::stdout().lock()));
    match result {
        Ok(code) => ExitCode::from(code as u8),
        Err(error) => {
            eprintln!("logq: {error}");
            ExitCode::from(error.exit_code() as u8)
        }
    }
}
