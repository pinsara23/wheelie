//! `wheelie`: the small command that talks to `wheelie-daemon`.
//!
//! Usage: `wheelie show`, `wheelie status` or `wheelie quit`.

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::process::ExitCode;

use wheelie_core::ipc::{self, Request, Response};

const USAGE: &str = "usage: wheelie <show|status|quit>";

fn main() -> ExitCode {
    let request = match std::env::args().nth(1).as_deref() {
        Some("show") => Request::Show,
        Some("status") => Request::Status,
        Some("quit") => Request::Quit,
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
