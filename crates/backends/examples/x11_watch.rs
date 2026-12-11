//! Prints live window events from the X11 backend and keeps an MRU list
//! up to date. Switch between apps, open and close windows, and watch the
//! order change. Stop with Ctrl+C.
//!
//! Run: cargo run -p wheelie-backends --example x11_watch

use wheelie_backends::{WindowBackend, WindowEvent, X11Backend};
use wheelie_core::MruList;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = X11Backend::connect()?;

    // Start from the stacking order (top window first).
    let mut mru = MruList::new();
    for window in backend.list_windows()?.iter().rev() {
        mru.focus(window.id);
    }
    print_order(&backend, &mru)?;

    let events = backend.subscribe()?;
    println!("Watching for window events... (Ctrl+C to stop)\n");

    for event in events {
        match event {
            WindowEvent::Opened(id) => println!("opened  {}", id.0),
            WindowEvent::Closed(id) => {
                println!("closed  {}", id.0);
                mru.remove(id);
            }
            WindowEvent::Focused(id) => {
                println!("focused {}", id.0);
                mru.focus(id);
            }
        }
        print_order(&backend, &mru)?;
    }

    println!("Event stream ended.");
    Ok(())
}

/// Prints the switchable windows in MRU order.
fn print_order(backend: &X11Backend, mru: &MruList) -> Result<(), Box<dyn std::error::Error>> {
    let mut windows = backend.list_windows()?;
    mru.sort(&mut windows);
    let apps: Vec<&str> = windows.iter().map(|w| w.app_id.as_str()).collect();
    println!("  MRU: {}\n", apps.join(" → "));
    Ok(())
}
