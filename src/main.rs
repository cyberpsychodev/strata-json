use std::{env, io, process::ExitCode};
use strata_json::{load, profile, read_data};
fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let arg = args.next().unwrap_or_default();
    if args.next().is_some() {
        return Err("Expected a single file or - for stdin".into());
    }
    if arg == "--version" || arg == "-V" {
        println!("strata-json {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if arg.is_empty() || arg == "--help" || arg == "-h" {
        println!("strata-json <FILE | ->\nProfile JSON or NDJSON as JSON. Use - for standard input (stdin).\nLaunch strata for the desktop interface.");
        return Ok(());
    }
    let data = if arg == "-" {
        profile(&read_data(io::stdin().lock())?)?
    } else {
        load(arg.as_ref())?
    };
    serde_json::to_writer_pretty(io::stdout().lock(), &data).map_err(|e| e.to_string())?;
    println!();
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("strata-json: {msg}");
            ExitCode::FAILURE
        }
    }
}
