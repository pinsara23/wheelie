//! `wheelie`: the small command that talks to `wheelie-daemon` and checks
//! configuration.
//!
//! Usage: `wheelie show`, `wheelie status`, `wheelie quit`, or
//! `wheelie config check [path]`.

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::ExitCode;

use wheelie_core::config::{self, Config};
use wheelie_core::ipc::{self, Request, Response};
use wheelie_ui::KeyMap;

const USAGE: &str = "usage: wheelie <show|status|quit|config check [path]>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let request = match args.first().map(String::as_str) {
        Some("show") if args.len() == 1 => Request::Show,
        Some("status") if args.len() == 1 => Request::Status,
        Some("quit") if args.len() == 1 => Request::Quit,
        Some("config") if args.get(1).map(String::as_str) == Some("check") && args.len() <= 3 => {
            let path = args
                .get(2)
                .map(PathBuf::from)
                .unwrap_or_else(config::config_path);
            return check_config(&path);
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    match send(&request) {
        Ok(Response::Ok) => ExitCode::SUCCESS,
        Ok(Response::Status { backend, apps }) => {
            println!("backend: {backend}");
            println!("apps (most recent first): {}", apps.join(", "));
            ExitCode::SUCCESS
        }
        Ok(Response::Error(message)) => {
            eprintln!("wheelie: the daemon reported an error: {message}");
            ExitCode::FAILURE
        }
        Err(err) => {
            eprintln!("wheelie: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Validates a TOML config file (syntax, colours, dimensions, and key names).
fn check_config(path: &std::path::Path) -> ExitCode {
    let exists = path.exists();
    let config = match Config::load_from(path) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("wheelie: config error in {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
    };
    if let Err(err) = KeyMap::from_config(&config.keys) {
        eprintln!("wheelie: config error in {}: {err}", path.display());
        return ExitCode::FAILURE;
    }

    if exists {
        println!("config OK: {} (theme: {})", path.display(), config.theme);
    } else {
        println!(
            "config OK: {} (not found, using defaults; theme: {})",
            path.display(),
            config.theme
        );
    }
    ExitCode::SUCCESS
}

/// Sends one request to the daemon and waits for its answer.
fn send(request: &Request) -> Result<Response, Box<dyn Error>> {
    let path = ipc::socket_path();
    let mut stream = UnixStream::connect(&path).map_err(|err| {
        format!(
            "can't reach the daemon at {} ({err}). Is wheelie-daemon running?",
            path.display()
        )
    })?;
    stream.write_all(ipc::encode(request)?.as_bytes())?;

    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    Ok(ipc::decode(&line)?)
}
