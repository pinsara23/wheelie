//! `wheelie-daemon`: runs in the background, keeps the window list and
//! MRU order up to date, answers the `wheelie` command over a Unix
//! socket, and shows the wheel.
//!
//! Threads: GTK runs on the main thread (it must), the socket server runs
//! tokio on its own thread, and a third thread follows live window events.

mod placement;
mod server;
mod state;
mod ui;

use std::cell::RefCell;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex};
use std::{env, fs, thread};

use anyhow::{Context, Result, bail};
use gtk::prelude::*;
use gtk::{gio, glib};
use wheelie_backends::{WindowBackend, WlrootsBackend, X11Backend};
use wheelie_core::{Config, Theme, config, ipc};
use wheelie_ui::KeyMap;

use crate::placement::Placement;
use crate::state::Daemon;
use crate::ui::Ui;

/// Any desktop backend, chosen at runtime and safe to move between threads.
type AnyBackend = Box<dyn WindowBackend + Send>;

/// The daemon state, shared by all three threads.
type Shared = Arc<Mutex<Daemon<AnyBackend>>>;

/// GTK application ID.
const APP_ID: &str = "io.github.pinsara23.Wheelie";

const USAGE: &str = "usage: wheelie-daemon [--backend x11|wlroots]";

/// Which window backend to connect to at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackendChoice {
    Auto,
    X11,
    Wlroots,
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let choice = parse_backend_arg(&args)?;
    let (backend, placement) = connect_backend(choice)?;
    println!("wheelie-daemon: using backend {}", backend.name());
    #[cfg(not(feature = "layer-shell"))]
    if matches!(placement, Placement::Wayland) {
        eprintln!(
            "wheelie-daemon: built without `layer-shell` feature; Wayland overlay will use a normal window (rebuild with `--features layer-shell` once libgtk4-layer-shell is installed)"
        );
    }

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
    // `connect_startup` takes an `Fn` closure, so wrap `Placement` in an
    // Option inside RefCell to move it out once on startup.
    let placement = RefCell::new(Some(placement));
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_startup(move |app| {
        let Some(placement) = placement.borrow_mut().take() else {
            return;
        };
        wheelie_ui::load_css(&theme);
        let ui = Ui::new(
            app.clone(),
            Arc::clone(&daemon),
            placement,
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

/// Parses `--backend x11|wlroots` (or `--backend=...`) from command-line args.
fn parse_backend_arg(args: &[String]) -> Result<BackendChoice> {
    match args {
        [] => Ok(BackendChoice::Auto),
        [flag, name] if flag == "--backend" => parse_backend_name(name),
        [arg] if let Some(name) = arg.strip_prefix("--backend=") => parse_backend_name(name),
        _ => bail!("{USAGE}"),
    }
}

fn parse_backend_name(name: &str) -> Result<BackendChoice> {
    match name {
        "x11" => Ok(BackendChoice::X11),
        "wlroots" => Ok(BackendChoice::Wlroots),
        other => bail!("unknown backend `{other}` (expected x11 or wlroots)\n{USAGE}"),
    }
}

/// Connects to the chosen (or auto-detected) window backend and builds its
/// matching [`Placement`].
fn connect_backend(choice: BackendChoice) -> Result<(AnyBackend, Placement)> {
    match choice {
        BackendChoice::X11 => connect_x11(),
        BackendChoice::Wlroots => connect_wlroots(),
        BackendChoice::Auto => {
            if env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) {
                match WlrootsBackend::connect() {
                    Ok(backend) => return Ok((Box::new(backend), Placement::Wayland)),
                    Err(err) => eprintln!(
                        "wheelie-daemon: wlroots unavailable ({err}); falling back to X11"
                    ),
                }
            }
            connect_x11()
        }
    }
}

fn connect_wlroots() -> Result<(AnyBackend, Placement)> {
    let backend = WlrootsBackend::connect().context("could not connect to wlroots Wayland")?;
    Ok((Box::new(backend), Placement::Wayland))
}

fn connect_x11() -> Result<(AnyBackend, Placement)> {
    let backend = X11Backend::connect().context("could not connect to X11")?;
    let placement = X11Backend::connect().context("could not connect to X11 for placement")?;
    Ok((Box::new(backend), Placement::X11(Box::new(placement))))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_backend_cli_flags() {
        assert_eq!(parse_backend_arg(&args(&[])).unwrap(), BackendChoice::Auto);
        assert_eq!(
            parse_backend_arg(&args(&["--backend", "x11"])).unwrap(),
            BackendChoice::X11
        );
        assert_eq!(
            parse_backend_arg(&args(&["--backend=wlroots"])).unwrap(),
            BackendChoice::Wlroots
        );
    }

    #[test]
    fn rejects_invalid_backend_cli_flags() {
        assert!(parse_backend_arg(&args(&["--backend", "kde"])).is_err());
        assert!(parse_backend_arg(&args(&["--backend"])).is_err());
        assert!(parse_backend_arg(&args(&["--unknown"])).is_err());
    }
}
