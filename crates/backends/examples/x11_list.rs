//! Lists your open windows through the X11 backend, shows the wheel Wheelie
//! would build, and optionally focuses a window.
//!
//! Run:   cargo run -p wheelie-backends --example x11_list
//! Focus: cargo run -p wheelie-backends --example x11_list -- <window id>

use wheelie_backends::{WindowBackend, X11Backend};
use wheelie_core::{Slice, WindowId, assign_slices, group_by_app};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut backend = X11Backend::connect()?;
    let windows = backend.list_windows()?;

    println!("{} windows (most recently raised first):", windows.len());
    for w in &windows {
        let workspace = match w.workspace {
            Some(n) => n.to_string(),
            None => "all".to_string(),
        };
        println!(
            "  {:>10}  ws {:<3}  {:<24}  {}",
            w.id.0, workspace, w.app_id, w.title
        );
    }

    println!("\nWheel preview:");
    let slices = assign_slices(group_by_app(windows));
    for (i, slice) in slices.iter().enumerate() {
        match slice {
            Slice::App(group) => {
                println!(
                    "  {}: {} ({} windows)",
                    i + 1,
                    group.app_id,
                    group.windows.len()
                );
            }
            Slice::More(groups) => println!("  {}: More... ({} apps)", i + 1, groups.len()),
        }
    }

    if let Some(arg) = std::env::args().nth(1) {
        let id = WindowId(arg.parse()?);
        backend.activate(id)?;
        println!("\nActivated window {}", id.0);
    }

    Ok(())
}
