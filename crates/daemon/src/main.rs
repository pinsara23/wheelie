//! `wheelie-daemon`: runs in the background, keeps the window list and
//! MRU order up to date, and answers the `wheelie` command over a Unix
//! socket.

mod state;

use std::sync::{Arc, Mutex};
use std::{fs, thread};

use anyhow::{Context, Result, anyhow, bail};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use wheelie_backends::{WindowBackend, X11Backend};
use wheelie_core::ipc::{self, Request, Response};

use crate::state::Daemon;

/// The daemon state, shared between the socket loop and the event thread.
type Shared = Arc<Mutex<Daemon<X11Backend>>>;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let backend = X11Backend::connect().context("could not connect to X11")?;
    let events = backend
        .subscribe()
        .context("could not watch window events")?;
    let daemon: Shared = Arc::new(Mutex::new(Daemon::new(backend)?));

    // Keep the MRU order up to date from live events, on its own thread.
    let watcher = Arc::clone(&daemon);
    thread::spawn(move || {
        for event in events {
            let Ok(mut state) = watcher.lock() else {
                break;
            };
            state.apply(event);
        }
    });

    let path = ipc::socket_path();
    if UnixStream::connect(&path).await.is_ok() {
        bail!("wheelie-daemon is already running ({})", path.display());
    }
    // A socket file left over from a crash would block `bind`.
    let _ = fs::remove_file(&path);
    let listener = UnixListener::bind(&path)
        .with_context(|| format!("could not listen on {}", path.display()))?;
    println!("wheelie-daemon: listening on {}", path.display());

    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let stream = match accepted {
                    Ok((stream, _)) => stream,
                    Err(err) => {
                        eprintln!("wheelie-daemon: accept failed: {err}");
                        continue;
                    }
                };
                match serve(stream, &daemon).await {
                    Ok(true) => break,
                    Ok(false) => {}
                    Err(err) => eprintln!("wheelie-daemon: {err:#}"),
                }
            }
            _ = tokio::signal::ctrl_c() => break,
        }
    }

    let _ = fs::remove_file(&path);
    println!("wheelie-daemon: stopped");
    Ok(())
}

/// Reads one request, answers it, and returns `true` if the daemon
/// should stop.
async fn serve(stream: UnixStream, daemon: &Shared) -> Result<bool> {
    let (reader, mut writer) = stream.into_split();
    let mut line = String::new();
    if BufReader::new(reader).read_line(&mut line).await? == 0 {
        // The other side connected and left without asking anything,
        // e.g. a second daemon checking whether we're running.
        return Ok(false);
    }

    let (response, quit) = match ipc::decode::<Request>(&line) {
        Ok(request) => {
            let mut state = daemon
                .lock()
                .map_err(|_| anyhow!("daemon state is poisoned"))?;
            (state.handle(&request), request == Request::Quit)
        }
        Err(err) => (Response::Error(format!("bad request: {err}")), false),
    };

    writer.write_all(ipc::encode(&response)?.as_bytes()).await?;
    Ok(quit)
}
