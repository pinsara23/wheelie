//! `wheelie-daemon`: runs in the background, keeps the window list and
//! MRU order up to date, answers the `wheelie` command over a Unix
//! socket, and shows the wheel.
//!
//! Threads: GTK runs on the main thread (it must), the socket server runs
//! tokio on its own thread, and a third thread follows X11 window events.

mod server;
mod state;
mod ui;

use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex};
use std::{fs, thread};

use anyhow::{Context, Result, bail};
use gtk::prelude::*;
use gtk::{gio, glib};
use wheelie_backends::{WindowBackend, X11Backend};
use wheelie_core::{Config, Theme, config, ipc};
use wheelie_ui::KeyMap;

use crate::state::Daemon;
use crate::ui::Ui;

/// The daemon state, shared by all three threads.
type Shared = Arc<Mutex<Daemon<X11Backend>>>;

/// GTK application ID.
const APP_ID: &str = "io.github.pinsara23.Wheelie";

fn main() -> Result<()> {
    let backend = X11Backend::connect().context("could not connect to X11")?;
    let events = backend
        .subscribe()
        .context("could not watch window events")?;
    let daemon: Shared = Arc::new(Mutex::new(Daemon::new(backend)?));

    // Thread 1: keep the MRU order up to date from live events.
    let watcher = Arc::clone(&daemon);
    thread::spawn(move || {
        for event in events {
            let Ok(mut state) = watcher.lock() else {
                break;
            };
            state.apply(event);
        }
    });

    // Claim the socket now, so problems show up before GTK starts.
    let path = ipc::socket_path();
    if UnixStream::connect(&path).is_ok() {
        bail!("wheelie-daemon is already running ({})", path.display());
    }
    let _ = fs::remove_file(&path); // left over from a crash
    let listener = UnixListener::bind(&path)
        .with_context(|| format!("could not listen on {}", path.display()))?;
    println!("wheelie-daemon: listening on {}", path.display());

    // Thread 2: the socket server. It talks to GTK through this channel.
    let (to_ui, from_server) = async_channel::unbounded();
    server::spawn(listener, path, Arc::clone(&daemon), to_ui)?;

    // Main thread: GTK.
    let (config, theme, keys) = load_config();
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_startup(move |app| {
        wheelie_ui::load_css(&theme);
        let ui = Ui::new(
            app.clone(),
            Arc::clone(&daemon),
            config.clone(),
            theme.clone(),
            keys.clone(),
        );
        ui.prewarm();
        let commands = from_server.clone();
        glib::spawn_future_local(async move {
            while let Ok(command) = commands.recv().await {
                ui.run_command(command);
            }
        });
    });
    app.connect_activate(|_| {}); // No window until someone runs `wheelie show`.

    // Keep running with no windows open.
    let _hold = app.hold();
    app.run_with_args::<&str>(&[]);
    println!("wheelie-daemon: stopped");
    Ok(())
}

/// Loads `config.toml`, resolves its theme, and validates key names, falling
/// back to defaults on any error.
fn load_config() -> (Config, Theme, KeyMap) {
    let path = config::config_path();
    let cfg = match Config::load_from(&path) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!(
                "wheelie-daemon: config error in {}: {err}; using defaults",
                path.display()
            );
            Config::default()
        }
    };
    let theme = match cfg.resolved_theme() {
        Ok(theme) => theme,
        Err(err) => {
            eprintln!(
                "wheelie-daemon: config error in {}: {err}; using default theme",
                path.display()
            );
            Theme::default()
        }
    };
    let keys = match KeyMap::from_config(&cfg.keys) {
        Ok(keys) => keys,
        Err(err) => {
            eprintln!(
                "wheelie-daemon: config error in {}: {err}; using default keys",
                path.display()
            );
            KeyMap::default()
        }
    };
    (cfg, theme, keys)
}
