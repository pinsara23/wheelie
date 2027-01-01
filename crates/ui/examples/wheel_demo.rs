//! An interactive wheel built from your real windows.
//!
//! Tab / Shift+Tab move, ` cycles windows of an app, 1-8 jump, and
//! Enter (or pressing and releasing Alt) switches. Esc closes.
//!
//! Run: cargo run -p wheelie-ui --example wheel_demo

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use wheelie_backends::{IconFinder, WindowBackend, X11Backend};
use wheelie_core::{Config, Slice, Wheel, assign_slices, group_by_app};
use wheelie_ui::{KeyAction, KeyMap, SliceView, WheelWidget, load_css};

/// Everything the key handlers need, shared between them.
struct State {
    wheel: RefCell<Wheel>,
    backend: RefCell<X11Backend>,
    views: Vec<SliceView>,
    view: WheelWidget,
    window: gtk::ApplicationWindow,
}

fn main() -> gtk::glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("io.github.pinsara23.WheelieDemo")
        .build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &gtk::Application) {
    let config = Config::load().unwrap_or_default();
    let theme = config.resolved_theme().unwrap_or_default();
    let keys_map = KeyMap::from_config(&config.keys).unwrap_or_default();
    load_css(&theme);

    let backend = match X11Backend::connect() {
        Ok(backend) => backend,
        Err(err) => {
            eprintln!("wheelie: {err}");
            return;
        }
    };
    let windows = backend.list_windows().unwrap_or_default();
    let wheel = Wheel::new(assign_slices(group_by_app(windows)));
    let views = slice_views(&wheel);

    let size = config.wheel.window_size();
    let view = WheelWidget::new(&views, &config.wheel, &theme);
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Wheelie")
        .decorated(false)
        .resizable(false)
        .default_width(size)
        .default_height(size)
        .child(view.widget())
        .build();

    let state = Rc::new(State {
        wheel: RefCell::new(wheel),
        backend: RefCell::new(backend),
        views,
        view,
        window: window.clone(),
    });
    refresh(&state);

    let keys = gtk::EventControllerKey::new();

    let on_key_down = Rc::clone(&state);
    let press_map = keys_map.clone();
    keys.connect_key_pressed(move |_, key, _, _| match press_map.on_press(key) {
        Some(action) => {
            handle(&on_key_down, action);
            gtk::glib::Propagation::Stop
        }
        None => gtk::glib::Propagation::Proceed,
    });

    let on_key_up = Rc::clone(&state);
    keys.connect_key_released(move |_, key, _, _| {
        if let Some(action) = keys_map.on_release(key) {
            handle(&on_key_up, action);
        }
    });

    window.add_controller(keys);
    window.present();
}

/// Applies one key action: moves the selection, or switches / closes.
fn handle(state: &State, action: KeyAction) {
    match action {
        KeyAction::Next => state.wheel.borrow_mut().select_next(),
        KeyAction::Prev => state.wheel.borrow_mut().select_prev(),
        KeyAction::CycleWindow => state.wheel.borrow_mut().cycle_window(),
        KeyAction::Jump(number) => {
            state.wheel.borrow_mut().select_number(number);
        }
        KeyAction::Cancel => {
            state.window.close();
            return;
        }
        KeyAction::Confirm => {
            let target = state.wheel.borrow().selected_window().map(|w| w.id);
            state.window.close();
            if let Some(id) = target
                && let Err(err) = state.backend.borrow_mut().activate(id)
            {
                eprintln!("wheelie: could not switch: {err}");
            }
            return;
        }
    }
    refresh(state);
}

/// Updates the highlight and the hub text from the wheel state.
fn refresh(state: &State) {
    let wheel = state.wheel.borrow();
    let index = wheel.selected_index();
    let label = index
        .and_then(|i| state.views.get(i))
        .map(|v| v.label.as_str())
        .unwrap_or("");
    let text = match (wheel.window_position(), wheel.selected_window()) {
        (Some((i, n)), Some(win)) if n > 1 => format!("{label}\n{}/{n}  {}", i + 1, win.title),
        _ => label.to_string(),
    };
    state.view.show_selection(index, &text);
}

/// One label + icon per slice, for drawing.
fn slice_views(wheel: &Wheel) -> Vec<SliceView> {
    let finder = IconFinder::new();
    wheel
        .slices()
        .iter()
        .map(|slice| match slice {
            Slice::App(group) => SliceView {
                label: finder
                    .name(&group.app_id)
                    .map(str::to_owned)
                    .unwrap_or_else(|| group.app_id.clone()),
                icon: finder.find(&group.app_id),
            },
            Slice::More(groups) => SliceView {
                label: format!("More… ({})", groups.len()),
                icon: None,
            },
        })
        .collect()
}
