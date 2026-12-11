//! Shows a static wheel built from your real open windows and icons.
//! Close it with Alt+F4.
//!
//! Run: cargo run -p wheelie-ui --example wheel_demo

use gtk::prelude::*;
use wheelie_backends::{IconFinder, WindowBackend, X11Backend};
use wheelie_core::{Slice, Wheel, assign_slices, group_by_app};
use wheelie_ui::{SliceView, WHEEL_SIZE, load_css, wheel_widget};

fn main() -> gtk::glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("io.github.pinsara23.WheelieDemo")
        .build();

    app.connect_activate(|app| {
        load_css();

        let (slices, selected) = match current_wheel() {
            Ok(wheel) => wheel,
            Err(err) => {
                eprintln!("wheelie: could not read windows: {err}");
                (Vec::new(), None)
            }
        };

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Wheelie")
            .decorated(false)
            .resizable(false)
            .default_width(WHEEL_SIZE)
            .default_height(WHEEL_SIZE)
            .child(&wheel_widget(&slices, selected))
            .build();
        window.present();
    });

    app.run()
}

/// Builds the wheel from the open windows: slice views plus the selection.
fn current_wheel() -> Result<(Vec<SliceView>, Option<usize>), Box<dyn std::error::Error>> {
    let backend = X11Backend::connect()?;
    let finder = IconFinder::new();

    let wheel = Wheel::new(assign_slices(group_by_app(backend.list_windows()?)));
    let views = wheel
        .slices()
        .iter()
        .map(|slice| match slice {
            Slice::App(group) => SliceView {
                label: group.app_id.clone(),
                icon: finder.find(&group.app_id),
            },
            Slice::More(groups) => SliceView {
                label: format!("More… ({})", groups.len()),
                icon: None,
            },
        })
        .collect();

    Ok((views, wheel.selected_index()))
}
