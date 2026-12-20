//! Minimal, intentionally limited Phase 0 CLI.
#![forbid(unsafe_code)]

use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match (args.next().as_deref(), args.next()) {
        (None | Some("--help" | "-h"), None) => {
            println!(
                "{} Phase 0\nUsage: onm-cli [--help | --version]\nNo graph execution is implemented yet.",
                onm_core::DISPLAY_NAME
            );
            ExitCode::SUCCESS
        }
        (Some("--version" | "-V"), None) => {
            println!("{} {}", onm_core::DISPLAY_NAME, onm_core::VERSION);
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Unsupported argument(s). Use --help.");
            ExitCode::from(2)
        }
    }
}
