//! The socket server: runs tokio on its own thread, answers the `wheelie`
//! command, and passes `Show` and `Quit` on to the GTK side.

use std::os::unix::net::UnixListener as StdUnixListener;
use std::path::PathBuf;
use std::sync::MutexGuard;
use std::thread::{self, JoinHandle};
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use async_channel::Sender;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use wheelie_backends::X11Backend;
use wheelie_core::ipc::{self, Request, Response};

use crate::Shared;
use crate::state::Daemon;
use crate::ui::UiCommand;

/// Starts the server on a new thread. `listener` is already bound, so
/// startup errors were reported before GTK started.
pub fn spawn(
    listener: StdUnixListener,
    path: PathBuf,
    daemon: Shared,
    to_ui: Sender<UiCommand>,
) -> Result<JoinHandle<()>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("could not start the async runtime")?;

    let handle = thread::spawn(move || {
        if let Err(err) = runtime.block_on(run(listener, &daemon, &to_ui)) {
            eprintln!("wheelie-daemon: server stopped: {err:#}");
        }
        let _ = std::fs::remove_file(&path);
        // Make sure GTK stops too, whatever ended the server.
        let _ = to_ui.send_blocking(UiCommand::Quit);
    });
    Ok(handle)
}

/// Accepts connections until `quit` or Ctrl+C.
async fn run(listener: StdUnixListener, daemon: &Shared, to_ui: &Sender<UiCommand>) -> Result<()> {
    listener.set_nonblocking(true)?;
    let listener = UnixListener::from_std(listener)?;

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
                match serve(stream, daemon, to_ui).await {
                    Ok(true) => return Ok(()),
                    Ok(false) => {}
                    Err(err) => eprintln!("wheelie-daemon: {err:#}"),
                }
            }
            _ = tokio::signal::ctrl_c() => return Ok(()),
        }
    }
}

/// Reads one request, answers it, and returns `true` if the daemon
/// should stop.
async fn serve(stream: UnixStream, daemon: &Shared, to_ui: &Sender<UiCommand>) -> Result<bool> {
    let requested = Instant::now();
    let (reader, mut writer) = stream.into_split();
    let mut line = String::new();
    if BufReader::new(reader).read_line(&mut line).await? == 0 {
        // The other side connected and left without asking anything,
        // e.g. a second daemon checking whether we're running.
        return Ok(false);
    }

    let request = ipc::decode::<Request>(&line);
    let response = match &request {
        Err(err) => Response::Error(format!("bad request: {err}")),
        Ok(Request::Show) => {
            // Build the wheel while holding the lock, then let go of it
            // before waiting on anything.
            let wheel = lock(daemon)?.wheel();
            match wheel {
                Ok(wheel) => {
                    to_ui.send(UiCommand::Show { wheel, requested }).await?;
                    Response::Ok
                }
                Err(err) => Response::Error(err.to_string()),
            }
        }
        Ok(other) => lock(daemon)?.handle(other),
    };

    writer.write_all(ipc::encode(&response)?.as_bytes()).await?;
    Ok(matches!(request, Ok(Request::Quit)))
}

/// Locks the daemon state, turning a poisoned lock into an error.
fn lock(daemon: &Shared) -> Result<MutexGuard<'_, Daemon<X11Backend>>> {
    daemon
        .lock()
        .map_err(|_| anyhow!("daemon state is poisoned"))
}
