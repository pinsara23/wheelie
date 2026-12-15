//! Shows which `.desktop` file and icon Wheelie finds for each open window.
//!
//! Run: cargo run -p wheelie-backends --example x11_icons

use wheelie_backends::{IconFinder, WindowBackend, X11Backend};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = X11Backend::connect()?;
    let finder = IconFinder::new();

    for window in backend.list_windows()? {
        println!("{}", window.app_id);
        match finder.entry_for(&window.app_id) {
            Some(entry) => {
                println!("  name:    {}", entry.name.as_deref().unwrap_or("(none)"));
                println!("  desktop: {}", entry.path.display());
            }
            None => println!("  desktop: (not found)"),
        }
        match finder.find(&window.app_id) {
            Some(icon) => println!("  icon:    {}", icon.display()),
            None => println!("  icon:    (not found)"),
        }
    }
    Ok(())
}
