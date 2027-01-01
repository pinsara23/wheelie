Wheelie: Progress Log

Updated at the end of every work session. The newest session goes at the top of the session log. Plan and decisions live in WHEELIE_PROJECT_GUIDE.md (repo copy: docs/PROJECT_GUIDE.md). This file records where we are and what we learned.

📍 Current position
	
Phase	Phase 2: More desktops + config
Current step	2.4 KDE backend (KWin script + D-Bus)
Status	Step 2.3 complete on branch feat/2.3-wlroots: 2.3a backend-agnostic daemon + Placement, 2.3b WlrootsBackend + wlr_list, 2.3c optional gtk4-layer-shell Overlay + CI/release build from source, 2.3d Sway/Hyprland README + docs/TESTING.md. 90 tests passing. Ready for nested Sway/Hyprland testing and PR/merge into main.
Branch	feat/2.3-wlroots (next: merge to main, then feat/2.4-kde)
Last updated	2027-01-02
Next actions
(Optional) Test the release download as a new user: unpack the tarball, ./scripts/wheelie-on.sh, Alt+Tab, ./scripts/wheelie-off.sh
Update docs/PROJECT_GUIDE.md tracker: Phase 1 ✅ (v0.1.0); decision log entries for the on/off scripts, GSK_RENDERER=cairo, release workflow
Consider quick polish before 2.1 (each small): friendly app names from .desktop Name=; slice outline; pre-warm the first wheel; daemon autostart (~/.config/autostart)
git switch -c feat/2.1-config and start step 2.1
Blockers / open questions
Centre label shows the raw app ID (firefox_firefox). Nicer: the .desktop Name= value (e.g. "Firefox"). Small follow-up for IconFinder.
Dark slices are hard to see on dark backgrounds; consider a thin outline (or leave for Phase 2 themes).
The "More…" slice can be selected but does nothing yet (second ring not built).
The daemon doesn't autostart; after logout/reboot, Alt+Tab does nothing until scripts/wheelie-on.sh (or wheelie-off.sh) is run. Autostart comes with packaging.
First wheel after daemon start is slower (~90 ms in debug, GTK warm-up); later ones ~15 ms. Could pre-warm at startup.
Memory: ~24–25 MB private (RssAnon) with GSK_RENDERER=cairo (measured on Xvfb); default GL renderer used much more on Xvfb. Still to measure on the real laptop.
✅ Completed steps
Step	Date	Commit / PR	Notes
Repo + README	2026-12-09	Initial commit	Repo pinsara23/wheelie created
0.1 Install Rust	2026-12-09	(no repo changes)	rustc/cargo 1.100.1 stable, rustfmt 1.11.0, clippy 0.1.100; rust-analyzer + Even Better TOML in VS Code; format-on-save enabled
0.2 Workspace	2026-12-09	530151f chore: set up cargo workspace with four crates, merged via PR from chore/0.2-workspace	4 crates, edition 2024, resolver 3, MSRV 1.85, workspace lints, LICENSE-MIT + LICENSE-APACHE, docs/PROJECT_GUIDE.md
0.3 CI	2026-12-10	ci: add GitHub Actions workflow for fmt, clippy and test + docs: add progress log and update project guide, PR from ci/0.3-github-actions	.github/workflows/ci.yml + README badge; first CI run green
1.1 Core types	2026-12-10	feat(core): add Window, AppGroup and Slice types, PR from feat/1.1-core-types	WindowId newtype, Window, AppGroup, Slice enum (App / More), SLICE_COUNT = 8; #![warn(missing_docs)] in core; template add() removed
1.2a Grouping	2026-12-10	feat(core): group windows by app in MRU order	crates/core/src/group.rs: group_by_app(Vec<Window>) -> Vec<AppGroup>; 4 tests
1.2b MRU tracker	2026-12-10	feat(core): add MRU list for window focus order, PR from feat/1.2-grouping-mru	crates/core/src/mru.rs: MruList with new, focus, remove, ids, sort; 5 tests (9 total in core)
1.3a Slices	2026-12-11	feat(core): assign app groups to wheel slices	crates/core/src/slices.rs: assign_slices (≤8 apps → one slice each; 9+ → 7 apps + More); 5 tests
1.3b Navigation	2026-12-11	feat(core): add wheel navigation for Tab, Shift+Tab and number keys, PR from feat/1.3-slices-navigation	crates/core/src/wheel.rs: Wheel with select_next, select_prev, select_number, selected; opens on slice 2; 7 tests (21 total in core)
1.4 Backend trait	2026-12-11	feat(backends): add WindowBackend trait and mock backend, PR from feat/1.4-backend-trait	crates/backends/src/lib.rs: WindowBackend (name, list_windows, activate, close) + BackendError (thiserror); mock.rs: MockBackend; 6 tests incl. full pipeline. Deps: wheelie-core (path) + thiserror = "2" (2.0.21)
1.5 X11 backend	2026-12-11	feat(backends): add X11 backend for listing and focusing windows + feat(backends): add x11_list example, PR from feat/1.5-x11-backend	crates/backends/src/x11.rs: X11Backend (connect, EWMH properties, _NET_ACTIVE_WINDOW / _NET_CLOSE_WINDOW requests); examples/x11_list.rs; 3 pure-helper tests (30 total). Dep: x11rb = "0.14" (0.14.0). Tested on the real Xorg session: lists 4 windows and focusing by ID works
1.6 X11 events	2026-12-11	feat(backends): add live window events with subscribe() + feat(backends): add x11_watch example, PR from feat/1.6-x11-events	WindowEvent (Opened / Closed / Focused) + subscribe() -> Receiver<WindowEvent> in the trait; X11 watcher thread on a second connection listening to root PropertyNotify; MockBackend::with_events; diff_clients; examples/x11_watch.rs; 4 new tests (34 total). Tested live: focus, open and close all reported and MRU order updated
1.7 Icon lookup	2026-12-11	feat(backends): find app icons from .desktop files and icon themes + feat(backends): add x11_icons example, PR from feat/1.7-icon-lookup	crates/backends/src/icons.rs: IconFinder (new, with_dirs, entry_for, find), DesktopEntry, scored matching, theme/pixmaps resolution; examples/x11_icons.rs; 8 tests (42 total). No new deps. Tested live: correct .desktop + icon for VS Code, Firefox (snap) and Terminal
1.8 GTK4 wheel	2026-12-11	build: raise MSRV to 1.92 and add gtk4 + ci: install GTK 4 before building + feat(ui): draw the 8-slice wheel with GTK4 + feat(ui): add wheel_demo example, PR from feat/1.8-gtk-wheel	crates/ui/src/geometry.rs (slice_angles, slice_middle, point_on_circle, 3 tests), crates/ui/src/wheel.rs (SliceView, wheel_widget, load_css, cairo draw_slices); examples/wheel_demo.rs; 45 tests total. Deps: gtk = { package = "gtk4", version = "0.11" } (0.11.5), wheelie-backends as a dev-dependency of ui. System: libgtk-4-dev (GTK 4.14.5). Tested live: wheel shows VS Code, Firefox, Terminal icons; slice 2 (Firefox) highlighted with its name in the hub; transparent background works
1.9 Keyboard	2026-12-11	feat(core): cycle through an app's windows in the wheel + feat(ui): map keys to wheel actions + feat(ui): make the wheel widget redraw on selection changes + feat(ui): make wheel_demo interactive, PR from feat/1.9-keyboard	core Wheel: window field, selected_window, window_position, cycle_window (resets on slice change; 10 wheel tests, core 24); ui keys.rs: KeyAction + on_press / on_release (3 tests); WheelWidget struct with show_selection (Rc<Cell<..>> + queue_draw); demo uses Rc<State> with RefCell fields + EventControllerKey. 52 tests total. Tested live: all six checks passed (Tab/Shift+Tab, 1–8, ` with "1/2"/"2/2", Enter switches, Alt release switches, Esc cancels)
1.10 Daemon + CLI	2026-12-11	build: add serde, serde_json, tokio and anyhow + feat(core): add the IPC protocol for wheelie and the daemon + feat(daemon): serve show, status and quit over a Unix socket + feat(ui): add the wheelie command, PR from feat/1.10-daemon	core ipc.rs: Request (Show / Status / Quit), Response (Ok / Status { backend, apps } / Error), socket_path(), encode / decode (JSON lines; 5 tests, core 29); daemon state.rs: generic Daemon<B: WindowBackend> (new, apply, handle, wheel_summary; 5 tests with MockBackend); daemon main.rs: #[tokio::main(flavor = "current_thread")], UnixListener, tokio::select! (accept vs Ctrl+C), watcher thread updating Arc<Mutex<Daemon>>, single-instance check; wheelie CLI (blocking std::os::unix::net::UnixStream, ExitCode). Deps: serde 1.0.230, serde_json 1.0.157, tokio 1.54.1, anyhow 1.0.105. 61 tests total. Tested live: status lists apps in MRU order, show prints 1:com.microsoft.VSCode 2:firefox_firefox 3:Gnome-terminal in the daemon, second daemon refused, quit stops it, status afterwards can't reach the daemon
1.11a Daemon shows the wheel	2026-12-11	feat(x11): add pointer query and place-and-focus for our own windows + feat(daemon): show the GTK wheel on wheelie show	backends: Pointer + X11Backend::pointer() / place_and_focus(); daemon split into main.rs (GTK on the main thread, app.hold(), NON_UNIQUE, glib::spawn_future_local), server.rs (tokio runtime built by hand on its own thread, std listener bound in main then UnixListener::from_std), ui.rs (Ui / OpenWheel, keys, centring on the monitor under the pointer, Rect with 3 tests), state.rs (wheel(), activate(), backend()); deps: async-channel 2, gdk4-x11 0.11, wheelie-ui in the daemon. 64 tests. Tested live: wheel centred + focused from wheelie show, keys, Enter, Esc, show-while-open = next, quit
1.11b Alt+Tab + release to switch	2026-12-11	feat(daemon): switch on Alt release and log the time to show the wheel + chore: add scripts to turn Wheelie on and off, PR from feat/1.11-wire-up	UiCommand::Show { wheel, requested }; 25 ms Alt poll (glib::timeout_add_local) only while the wheel is open and only if Alt was held when it opened; open-time log; scripts/wheelie-on.sh / wheelie-off.sh (build, start daemon with GSK_RENDERER=cairo, back up + disable GNOME switcher keys, add/remove a custom <Alt>Tab keybinding via gsettings). MVP demo passed: Alt+Tab opens the wheel in 12–24 ms (13 opens, avg ~16 ms), release switches
1.12a Release prep	2026-12-11	build: optimise the release profile (lto, strip) + chore(scripts): find binaries in release downloads + docs: update README and add CHANGELOG for v0.1.0	[profile.release] lto = true, codegen-units = 1, strip = true → wheelie 370K, wheelie-daemon 866K on the laptop; scripts use target/release/ when Cargo.toml is present, else bin/; README (status, features, install from release/source, commands, known limitations), CHANGELOG.md (Keep a Changelog, 0.1.0)
1.12b Release v0.1.0	2026-12-12	docs: add demo GIF + ci: build and publish releases from version tags, PR #12 from release/0.1.0 merged as f1e0214; annotated tag v0.1.0 on f1e0214	docs/demo.gif (GNOME screen recorder → ffmpeg palettegen); .github/workflows/release.yml (on v* tags: GTK install, test, release build, package wheelie-v0.1.0/{bin,scripts,README,CHANGELOG,licences} → wheelie-v0.1.0-x86_64-linux.tar.gz + .sha256, softprops/action-gh-release@v2 with generated notes). Release workflow green; GitHub release v0.1.0 published. Phase 1 complete.
Polish before 2.1	2026-12-15	ef6b8fe feat(icons): show friendly app names from .desktop Name= in hub + ac7dd79 perf(daemon): pre-warm GTK at startup so the first open is fast + 257e700 chore(scripts): add optional daemon autostart in wheelie-on/off (branch chore/polish-before-2.1)	DesktopEntry.name + IconFinder::name() with fallback to app_id (+2 unit tests, 66 total); Ui::prewarm() builds, invisibly maps, and closes a hidden wheel on startup (release first-open 39–57 ms → 5–8 ms); wheelie-on.sh writes ~/.config/autostart/wheelie-daemon.desktop (optional --no-autostart) with env GSK_RENDERER=cairo, wheelie-off.sh removes it; PROJECT_GUIDE.md tracker updated to Phase 1 done (v0.1.0).
2.1 TOML config	2026-12-16	feat(config): add TOML config, open animation, and config check (branch feat/2.1-config)	crates/core/src/config.rs (Config, KeysConfig, WheelConfig, ColorsConfig, AnimationConfig, Color #rrggbb/#rrggbbaa, config_path, ConfigError); ui KeyMap (gdk::Key::from_name + KeyError), config-driven WheelWidget + ease_out_cubic open animation, wheelie config check; daemon startup load with fallback to defaults; docs/config.example.toml + README section. Dep: toml = "0.8" (0.8.23). 77 tests total.
2.2 Themes	2027-01-01	feat(theme): add built-in dark, light and gta themes with slice outlines (branch feat/2.2-themes)	crates/core/src/theme.rs (Theme, ThemeError, BUILTIN_THEMES, dark/light/gta palettes, with_overrides); Config.theme = "dark" default + Option<Color> overrides in ColorsConfig (with outline and selected alias); crates/ui reads all colours, opacity and font_size from Theme and strokes 1.5 px slice/hub outlines via cairo fill_preserve + stroke; docs/config.example.toml + README Themes guide. 83 tests total.
2.3a + 2.3b Backend-agnostic daemon + wlroots backend	2027-01-01	ad01c67 feat(backends): add wlroots backend and make daemon backend agnostic (branch feat/2.3-wlroots)	Blanket impl WindowBackend for Box<B: WindowBackend + ?Sized>; crates/daemon/src/placement.rs (Placement::X11(Box<X11Backend>) / Placement::Wayland, Rect + 4 tests); --backend x11|wlroots + WAYLAND_DISPLAY auto-detect (+2 CLI tests); crates/backends/src/wlroots.rs (WlrootsBackend via zwlr_foreign_toplevel_manager_v1, blocking_dispatch thread, WindowTracker + 4 unit tests, examples/wlr_list.rs). Deps: wayland-client 0.31.15, wayland-protocols-wlr 0.3.12. 90 tests total.
2.3c + 2.3d Layer-shell overlay + Sway/Hyprland docs	2027-01-02	feat(wayland): add gtk4-layer-shell overlay and Sway/Hyprland docs (branch feat/2.3-wlroots)	Optional `layer-shell` Cargo feature in wheelie-daemon (gtk4-layer-shell = "0.8" matching gtk4 0.11 and MSRV 1.92); Placement::configure attaches Overlay layer, no anchors (centred), KeyboardMode::Exclusive (Alt release via GTK key event, no polling), and configure_prewarm uses Overlay + KeyboardMode::None so pre-warming never disturbs tiled windows; CI + release workflows build gtk4-layer-shell v1.3.0 from source on ubuntu-24.04; README runtime deps + Sway/Hyprland setup + docs/TESTING.md checklists. 90 tests total.
🔍 Findings

Technical discoveries, gotchas and things that worked or didn't. Add to this, don't delete.

Date	Area	Finding
2026-12-09	Wayland	Ubuntu 24.04 GNOME runs on Wayland by default, which blocks window listing for normal apps. The MVP uses the Xorg session.
2026-12-09	Dev setup	Keep Rust repos on ext4 (~/projects/wheelie), not the NTFS (ntfs3) partition: NTFS causes git file-mode noise, slow target/ writes, and the New Volume path has a space. Check with df -T ..
2026-12-09	Rust	cargo new now defaults to edition 2024 (stable since 1.85). Project switched from 2021 to 2024.
2026-12-09	Cargo	A package named core would clash with Rust's built-in core crate. Packages are named wheelie-*; folders keep short names. In code, wheelie-core is wheelie_core.
2026-12-09	Cargo	Rust 1.100's cargo warns on unused_dependencies (member crates) and unused_workspace_dependencies (root [workspace.dependencies]). Add a dependency in both places only in the step that first uses it.
2026-12-09	Cargo	Cargo manifest warnings are not turned into errors by cargo clippy -- -D warnings; they only show on build. Check cargo build output is warning-free too.
2026-12-09	Cargo	cargo new runs git init if the new crate's parent folder doesn't exist yet (it did for crates/core, created first, but not for the others). Use cargo new --vcs none inside the repo.
2026-12-09	Cargo	A virtual workspace manifest must set resolver explicitly ("3" for edition 2024). cargo new inside a workspace adds the crate to members automatically.
2026-12-09	Licensing	GitHub's "add a license" created a single Apache LICENSE. For the Rust-style dual license it was renamed with git mv LICENSE LICENSE-APACHE and LICENSE-MIT added.
2026-12-10	Rust	#![warn(missing_docs)] at the top of core/src/lib.rs + clippy's -D warnings in CI = a missing doc comment on any public item fails the build. Kept to core only for now.
2026-12-10	Design	WindowId wraps u64 (X11 IDs are u32) to leave room for other backends' handles. Window.workspace is Option<u32>: None = sticky / all workspaces.
2026-12-10	Design	Core types own their data (String, Vec), not &str, so no lifetimes are needed and values can move freely between backend, core and UI.
2026-12-10	Design	Grouping keeps order with a Vec<AppGroup> plus a HashMap<String, usize> (app ID → index). A HashMap alone would lose the MRU order.
2026-12-10	Rust	match map.get(&k) { Some(&i) => ..., None => map.insert(...) } compiles: &i copies the value out, so the borrow of the map has ended by the time insert runs.
2026-12-10	Rust	sort_by_key is a stable sort. MruList::sort relies on that: never-focused windows (key usize::MAX) keep their original order at the end.
2026-12-10	Testing	Writing tests first with todo!() as the function body compiles, then fails, then goes green: an easy TDD loop. use super::* in a test module also brings in the parent's use imports.
2026-12-10	Workflow	Switched to Claude giving complete code per step with simple explanations (first Rust project). Project instructions and guide section 6 updated.
2026-12-11	Design	With 9+ apps, slices 1–7 are apps and slice 8 is More holding all remaining apps in MRU order (split_off(SLICE_COUNT - 1)).
2026-12-11	Design	Wheel::new pre-selects slice 2 (index 1), the previous app, like Alt+Tab; with 0 or 1 slices it uses index 0. selected_index() returns None for an empty wheel.
2026-12-11	Rust	usize can't go below 0 (0 - 1 panics in debug builds). Wrap backwards with (i + len - 1) % len; turn 1-based key numbers into indexes with checked_sub(1).
2026-12-11	Clippy	Avoid naming a method next on a non-iterator type: clippy's should_implement_trait lint expects Iterator. Used select_next / select_prev.
2026-12-11	Design	WindowBackend has name, list_windows (&self), activate and close (&mut self). subscribe() is deferred to step 1.6 because it needs async. Guide section 3 updated to match.
2026-12-11	Design	The daemon will hold the backend as Box<dyn WindowBackend> (chosen at runtime); generic <B: WindowBackend> functions are fine where the type is known at compile time.
2026-12-11	Cargo	thiserror = "2" resolved to 2.0.21. wheelie-core added to [workspace.dependencies] as { path = "crates/core" }; cargo build stayed warning-free, confirming both deps count as used.
2026-12-11	Testing	MockBackend lives in normal (non-test) code so the daemon's tests can use it later. The full-pipeline test (list → group → slices → wheel → activate) is the first test across crates.
2026-12-11	X11	x11rb 0.14.0 is pure Rust (RustConnection), so no system packages are needed and CI is unchanged. Atoms are fetched once with atom_manager!, placed in a private mod atoms so missing_docs doesn't complain about the generated struct.
2026-12-11	X11	_NET_CLIENT_LIST_STACKING reversed gives "most recently raised first", a good starting order. It is not true focus MRU; step 1.6 tracks _NET_ACTIVE_WINDOW changes into MruList.
2026-12-11	X11	Windows are filtered by _NET_WM_WINDOW_TYPE (unset, NORMAL or DIALOG) and _NET_WM_STATE_SKIP_TASKBAR. On GNOME Xorg this gave exactly the 4 real app windows; no panels or desktop.
2026-12-11	X11	Focusing works by sending a _NET_ACTIVE_WINDOW client message to the root window with source = 2 (pager/switcher) and CURRENT_TIME. Confirmed working on GNOME Xorg (mutter).
2026-12-11	X11	Real WM_CLASS values: snap Firefox = firefox_firefox, VS Code = com.microsoft.VSCode, image viewer = Eog, terminal = Gnome-terminal. Icon lookup (1.7) must match .desktop StartupWMClass, and case-insensitively.
2026-12-11	X11	Firefox showed workspace all (_NET_WM_DESKTOP = 0xFFFFFFFF): likely on a second monitor (GNOME puts secondary-monitor windows on all workspaces) or "Always on Visible Workspace". Handled as workspace: None.
2026-12-11	X11	X11 window IDs are printed in decimal by the example (e.g. 56623111); activate checks the ID is still in the client list and returns WindowNotFound otherwise (verified with a fake ID).
2026-12-11	Design	Changed from the guide: live events use a std thread + std::sync::mpsc channel, not an async stream. subscribe() is now in the trait and returns Receiver<WindowEvent>. tokio arrives at step 1.10 and can bridge from this channel.
2026-12-11	X11	The watcher uses its own X connection (blocking wait_for_event would otherwise stall listing/focusing) and selects PROPERTY_CHANGE on the root window. It reacts to _NET_CLIENT_LIST_STACKING (diff → opened/closed) and _NET_ACTIVE_WINDOW (→ focused). Focus 0 (desktop) is ignored.
2026-12-11	X11	Live test on GNOME Xorg: focus changes, a new VS Code window opening and closing were all reported correctly. A new window appears at the end of the MRU list until it is focused (expected: MruList::sort puts unknown IDs last).
2026-12-11	X11	The watcher thread only notices the receiver is gone on its next event (it is blocked in wait_for_event). Fine for now; the daemon will keep the receiver alive for its whole life.
2026-12-11	Testing	MockBackend::with_events + subscribe() replays fixed events through a real channel; the channel closes when subscribe returns (sender dropped), so rx.iter().collect() finishes.
2026-12-11	Icons	.desktop matching is scored (case-insensitive): 4 = StartupWMClass, 3 = file name, 2 = Icon= value, 1 = loose match on the last ./-/_ part of file name, Exec program or icon. Ties prefer entries without NoDisplay=true.
2026-12-11	Icons	Real results on Ubuntu 24.04: VS Code → /usr/share/applications/com.microsoft.VSCode.desktop (file-name match, beats com.microsoft.VSCode.UrlHandler.desktop) → /usr/share/pixmaps/vscode.png; snap Firefox → /var/lib/snapd/desktop/applications/firefox_firefox.desktop → absolute Icon=/snap/firefox/current/default256.png; Terminal → org.gnome.Terminal.desktop (loose "terminal" match) → /usr/share/icons/hicolor/scalable/apps/org.gnome.Terminal.svg.
2026-12-11	Icons	Search folders: $XDG_DATA_HOME (or ~/.local/share), every $XDG_DATA_DIRS entry, plus /var/lib/snapd/desktop and the Flatpak export dirs (deduplicated). Icon themes searched: hicolor → Yaru → Adwaita, sizes scalable → 48x48, .svg before .png, then /usr/share/pixmaps. Simplified vs the full icon-theme spec (no index.theme inheritance); good enough so far.
2026-12-11	Icons	Not yet handled: the _NET_WM_ICON fallback for apps with no .desktop file (planned for later), and a generic fallback icon (the UI will provide one in 1.8).
2026-12-11	Cargo	MSRV raised 1.85 → 1.92: gtk4 0.11 declares rust-version = 1.92. Locked decision updated in the guide.
2026-12-11	GTK	gtk4 0.11.5 (with glib/gio/cairo 0.22) builds against Ubuntu 24.04's GTK 4.14.5 with default features. Renamed in the workspace as gtk = { package = "gtk4", ... } so code uses gtk::. First build ~25 s.
2026-12-11	GTK	Wheel = gtk::Overlay of a DrawingArea (cairo: 8 ring segments via arc + arc_negative, numbers, hub) + a gtk::Fixed with gtk::Images at computed positions + a centre Label. Missing icons fall back to the application-x-executable theme icon.
2026-12-11	GTK	Transparent window: CSS window { background: transparent; } + decorated(false) works on GNOME Xorg (compositor on). Without a compositor (e.g. Xvfb) the background is black.
2026-12-11	GTK	An undecorated GTK4 window opens at the top-left of the screen; GTK4 has no API to position windows. Centring needs an X11 request (later) or layer-shell on Wayland.
2026-12-11	CI	CI needs sudo apt-get update && sudo apt-get install -y libgtk-4-dev before any cargo step now that wheelie-ui links GTK.
2026-12-11	Testing	Geometry is pure and unit-tested (float comparisons with a tolerance, never ==); the drawing itself was checked by rendering on a virtual X server (Xvfb + xwd) before handing over, then on the real desktop.
2026-12-11	Design	Window cycling lives in core: Wheel keeps a window index inside the selected app (reset to 0, the app's most recent window, whenever the slice changes). selected_window() is the single answer to "what do we switch to?"; More gives None for now.
2026-12-11	GTK	Shift+Tab arrives as the separate keysym ISO_Left_Tab, so no modifier check is needed. Number keys are read via Key::to_unicode() → to_digit(10). Key mapping is a pure function (on_press / on_release → KeyAction) and unit-testable without a display.
2026-12-11	GTK	Redraw pattern: the selection lives in an Rc<Cell<Option<usize>>> shared with the draw closure; show_selection sets it and calls queue_draw(). Shared mutable app state for callbacks: one Rc<State> with RefCell fields, short borrows only (a borrow_mut while another borrow is alive would panic at runtime).
2026-12-11	GTK	Hub label: no wrapping, max_width_chars(16) + EllipsizeMode::End ellipsizes each \n-separated line, so long window titles stay inside the hub (checked on Xvfb).
2026-12-11	Clippy	clippy::collapsible_if (Rust 1.97+) wants nested if lets written as a let chain: if let Some(x) = a && let Err(e) = b(x) { .. } (edition 2024).
2026-12-11	UX	In the demo, Alt-release confirm only fires if Alt was pressed while the wheel had focus; Enter is an extra confirm key. In the real flow (1.11) Alt is already held from the Alt+Tab shortcut.
2026-12-11	IPC	Protocol = one line of JSON per message ("Show", {"Status":{"backend":"x11","apps":[..]}}). JSON escapes newlines inside strings, so "read one line" always reads exactly one message. Types live in core::ipc (serde only, no tokio in core).
2026-12-11	IPC	Socket at $XDG_RUNTIME_DIR/wheelie.sock (/run/user/1000/wheelie.sock), falling back to the temp dir. Daemon refuses to start if another daemon answers on it; a leftover socket file (after a crash) is removed before bind. Socket removed on quit and on Ctrl+C (tokio::select!).
2026-12-11	Daemon	Daemon state is only the MRU order + backend; every request re-reads the window list from X11 and sorts it, so the list is never stale. Daemon<B: WindowBackend> is generic so it's unit-tested with MockBackend (no X11, no sockets).
2026-12-11	Daemon	Threads: watcher thread (blocking for event in rx) and the tokio socket loop share Arc<Mutex<Daemon<X11Backend>>>; the std Mutex guard is dropped before any .await. current_thread tokio flavour is enough for one tiny request at a time; requests are served one after another (no spawned tasks).
2026-12-11	Daemon	A connection that sends nothing (e.g. the second daemon's "is anyone there?" probe) caused Broken pipe when replying; fixed by returning early when read_line reads 0 bytes.
2026-12-11	CLI	wheelie uses the blocking std::os::unix::net::UnixStream (no tokio) for a fast start; exit codes 0 = ok, 1 = error, 2 = usage. Run in dev with cargo run -q -p wheelie-ui --bin wheelie -- status.
2026-12-11	Design	Plan for 1.11: GTK must own the main thread, so the daemon will move tokio to a background thread and send Show requests to the GTK side through a channel.
2026-12-11	Daemon	Final 1.11 shape: 3 threads. Main = GTK (app.hold() keeps it alive with no windows; NON_UNIQUE skips GTK's D-Bus uniqueness since the socket already does that; run_with_args::<&str>(&[])). Socket thread = tokio runtime built with Builder::new_current_thread().enable_all() and block_on. Watcher thread = X11 events → MRU. tokio → GTK via async_channel::unbounded, received with glib::spawn_future_local.
2026-12-11	Daemon	The socket is bound with the std UnixListener in main (so "already running" errors appear before GTK starts) and handed to tokio with set_nonblocking(true) + UnixListener::from_std inside the runtime. When the server ends for any reason it removes the socket file and sends Quit to GTK.
2026-12-11	X11	Focus for a window opened by a background program works on GNOME Xorg by sending _NET_ACTIVE_WINDOW (source = 2) for our own window right after it maps (connect_map), using its XID from gdk4_x11::X11Surface::xid(). Centring = configure_window(x, y) on the monitor containing the pointer (QueryPointer), monitor rects from gdk::Display::monitors() × scale_factor().
2026-12-11	UX	A repeated Alt+Tab while the wheel is open re-runs the GNOME shortcut (the global grab wins over the focused window), so Show while open is treated as Next. Alt+Shift+Tab is unbound, so Shift+Tab reaches the wheel (Prev).
2026-12-11	UX	Release-to-switch uses a 25 ms poll of the Alt state (QueryPointer mask MOD1) while the wheel is open, started only if Alt was held at open time. Robust even if the key-release event never reaches the window; opening from a terminal (no Alt) keeps the wheel open until Enter/Esc.
2026-12-11	Perf	Open time (request → mapped) on the real laptop, release build: 12, 13, 14, 15, 15, 16, 17, 17, 18, 19, 22, 24 ms (avg ~16 ms). Target < 50 ms met. Xvfb debug: first open ~94 ms (GTK warm-up), then 14–16 ms. CLI round trip ~4 ms.
2026-12-11	Perf	Idle CPU: 0 ticks over 5 s (event-driven; no polling while the wheel is closed). Memory on Xvfb with GSK_RENDERER=cairo: RssAnon ~24–25 MB, RssFile ~70–75 MB (shared GTK/graphics libs). Default GL renderer on Xvfb (software GL) grew to ~170 MB RSS, so the scripts start the daemon with GSK_RENDERER=cairo (env var can't be set in code: set_var is unsafe in edition 2024 and unsafe_code is forbidden).
2026-12-11	GNOME	Alt+Tab binding via gsettings: free org.gnome.desktop.wm.keybindings switch-applications, switch-applications-backward, switch-windows, switch-windows-backward (backed up to ~/.local/state/wheelie/gnome-switcher-backup.txt), add a custom keybinding at /org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/wheelie/ (name, command, binding = '<Alt>Tab') and append its path to custom-keybindings without touching other entries. Scripts tested against a keyfile gsettings backend (on, on again, off).
2026-12-11	Tooling	xdotool windowclose destroys a window outright, which makes GDK abort with BadDrawable; not a real-world case (Alt+F4 sends WM_DELETE_WINDOW). Use xdotool keydown/keyup alt to simulate Alt on Xvfb.
2026-12-11	Release	[profile.release] with lto = true, codegen-units = 1, strip = true shrinks binaries from 0.60 MB / 1.79 MB to 0.40 MB / 0.90 MB (wheelie / wheelie-daemon); release build ~75 s on 2 cores. On the laptop: 370K / 866K.
2026-12-12	Release	A tag-triggered workflow only runs if the tagged commit contains the workflow file, and only when the tag is pushed (git push origin v0.1.0); merging release.yml alone shows "0 workflow runs". Tag main after merging the release PR. Annotated tags (git tag -a) carry author, date and message.
2026-12-12	Release	Release tarball layout: wheelie-v0.1.0/{bin/wheelie, bin/wheelie-daemon, scripts/wheelie-on.sh, scripts/wheelie-off.sh, README.md, CHANGELOG.md, LICENSE-MIT, LICENSE-APACHE} + a SHA-256 file. Built on ubuntu-24.04, so it needs glibc from Ubuntu 24.04 or newer and libgtk-4-1 at runtime.
2026-12-12	Docs	Demo GIF: GNOME recorder (Ctrl+Shift+Alt+R or PrtSc → video) to ~/Videos/Screencasts/*.webm, then ffmpeg -ss 1 -t 8 -i in.webm -vf "fps=15,scale=800:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse" -loop 0 docs/demo.gif.
2026-12-15	Icons	Reading Name= from [Desktop Entry] (ignoring empty values, Name[lang]=, and [Desktop Action] sections) lets the wheel hub show friendly names (e.g. "Firefox Web Browser", "Terminal") while falling back cleanly to app_id.
2026-12-15	Perf	GTK pre-warming: WidgetExt::realize() alone only shaved ~9 ms off debug first-open (66 → 58 ms) because layout, font loading, and GSK/Cairo renderer init happen on map/paint. Building one non-focusable, opacity(0.0) wheel window at startup, presenting it, and closing it in connect_map via glib::idle_add_local_once cut first-open time from 60–72 ms → 8–9 ms (debug) and 39–57 ms → 5–8 ms (release).
2026-12-15	Scripts	Autostart uses ${XDG_CONFIG_HOME:-$HOME/.config}/autostart/wheelie-daemon.desktop with Exec=env GSK_RENDERER=cairo "$DAEMON" so login startup inherits the Cairo renderer; wheelie-on.sh supports --no-autostart and wheelie-off.sh removes the file. Tested safely with isolated XDG_* and GSETTINGS_BACKEND=keyfile.
2026-12-16	Config	#[serde(default)] on Config and every section struct means empty or partial TOML files fill in missing fields from Default::default(). Custom Deserialize for Color validates #rrggbb / #rrggbbaa during TOML parsing.
2026-12-16	GTK	gdk::Key::from_name() wraps gdk_keyval_from_name and works without initializing GTK or a display, so KeyMap::from_config() is unit-testable in cargo test and usable directly in `wheelie config check`.
2026-12-16	UX	Open animation scales slices from 85%→100% and fades the overlay opacity with cubic ease-out over animation.speed_ms using a 16 ms glib::timeout_add_local timer (ControlFlow::Break when done or closed; no timer at all when speed_ms == 0). Keeps < 50 ms open time and 0% idle CPU.
2027-01-01	Themes	Making ColorsConfig fields Option<Color> lets Config distinguish "omitted (inherit from chosen theme)" from "explicitly overridden". #[serde(alias = "selected")] accepts both slice_selected and selected in TOML.
2027-01-01	GTK	Cairo's fill_preserve() keeps the current path after filling a slice so stroke() can immediately draw a crisp 1.5 px outline around the exact same arc segment without rebuilding the path. Applying theme.opacity to root.set_opacity() dims slices, outlines, icons, and text uniformly without double-multiplying alpha.
2027-01-01	Wayland	Ubuntu 24.04 (noble) apt repos do NOT package libgtk4-layer-shell-dev (only GTK 3's libgtk-layer-shell-dev). Agreed plan for 2.3c: keep gtk4-layer-shell behind an optional Cargo feature (`layer-shell`) and build gtk4-layer-shell from source (meson/ninja) in CI and release workflows.
2027-01-01	Wayland	Wayland has no global window IDs: WlrootsBackend keeps a single Wayland Connection + background blocking_dispatch thread sharing Arc<Mutex<SharedState>> so list_windows(), activate(), close(), and subscribe() all see the exact same u64 WindowId <-> ZwlrForeignToplevelHandleV1 mapping with 0% idle CPU.
2027-01-01	Wayland	wayland-client 0.31 requires event_created_child! on Dispatch<ZwlrForeignToplevelManagerV1, ()> for EVT_TOPLEVEL_OPCODE so server-created ZwlrForeignToplevelHandleV1 objects attach cleanly to the event queue.
2027-01-01	Clippy	Rust 1.100 clippy::chunks_exact_to_as_chunks prefers slice::as_chunks::<4>() over chunks_exact(4) for fixed-size byte chunks, yielding &[u8; 4] directly without manual array indexing.
2027-01-02	Cargo	gtk4-layer-shell 0.9.0 requires rust-version 1.93 (exceeding workspace MSRV 1.92); gtk4-layer-shell 0.8.1 has MSRV 1.85 and matches gtk4 0.11 + glib 0.22 cleanly. Using `dep:gtk4-layer-shell` with `optional = true` keeps default builds on Ubuntu 24.04 warning-free without installing the C library.
2027-01-02	Wayland	Configuring the startup pre-warm window on Wayland with Layer::Overlay + KeyboardMode::None (via Placement::configure_prewarm) prevents the invisible pre-warm window from briefly appearing in the Sway/Hyprland tiling tree.
🦀 Rust concepts learned
Concept	Learned in step	My notes / where to read more
rustup, toolchains, components	0.1	rustup manages toolchains (stable); rustfmt, clippy, rust-analyzer are components. https://rust-lang.github.io/rustup/
cargo basics	0.1	cargo new, build, run, test, fmt, clippy. https://doc.rust-lang.org/cargo/
Macros (println!)	0.1 / 0.2	The ! marks a macro; macros can take a variable number of arguments. Book ch. 19.5
Crate vs package	0.2	Crate = one compilation unit; package = folder with Cargo.toml, max 1 lib + any number of bins. Book ch. 7.1
Library vs binary crate	0.2	src/lib.rs (importable) vs src/main.rs (executable). [[bin]] renames a binary (wheelie-ui → wheelie).
Workspaces	0.2	Virtual manifest, shared Cargo.lock + target/, [workspace.package] inherited with field.workspace = true. Book ch. 14.3
Workspace dependencies	0.2	Versions in [workspace.dependencies], members use name.workspace = true.
Lints ([workspace.lints])	0.2	unsafe_code = "forbid"; crates opt in with [lints] workspace = true (not inherited automatically).
Editions	0.2	Opt-in language changes per crate; crates of different editions still link together.
Unit tests (#[cfg(test)], #[test])	0.2	Template it_works test in each lib.rs; run with cargo test. Book ch. 11
Dual licensing (SPDX MIT OR Apache-2.0)	0.2	Users pick either; Apache adds a patent grant. Rust ecosystem convention.
CI with GitHub Actions	0.3	Workflow YAML → jobs on fresh VMs → steps (run: / uses:). Same fmt/clippy/test commands as local.
Structs (named fields, pub fields)	1.1	Fields are private by default even on a pub struct. Book ch. 5
Newtype pattern (tuple struct)	1.1	struct WindowId(pub u64): type safety at zero runtime cost. Book ch. 20.3
#[derive] traits	1.1	Debug, Clone, Copy, PartialEq/Eq, Hash. Copy only for types without heap data (no String/Vec). Book appendix C
Enums with data	1.1	Slice::App(AppGroup) / Slice::More(Vec<AppGroup>); handled with match later. Book ch. 6
Option<T>	1.1	Some(x) / None instead of null. Book ch. 6.1
Ownership: String vs &str	1.1	Owned fields avoid lifetimes; moving a struct moves its data. Book ch. 4
const, usize	1.1	Compile-time constants; usize is the type for lengths/indexes. Book ch. 3.1
Doc comments + crate attributes	1.1	//! crate docs, /// item docs, #![...] applies to the whole crate. View with cargo doc --open.
Modules (mod, pub use)	1.2a	pub mod group; loads group.rs; pub use re-exports so users write wheelie_core::group_by_app. Book ch. 7
let mut	1.2a	Variables are immutable unless marked mut. Book ch. 3.1
Vec, HashMap	1.2a	Growable list; key → value map. Book ch. 8
Moving, borrowing, cloning	1.2a	for x in vec moves items out; &x borrows to look; .clone() copies when you need a value twice. Book ch. 4
match	1.2a	Like switch, but every case must be handled. Book ch. 6.2
Implicit return	1.2a	The last expression without ; is the function's return value. Book ch. 3.3
Iterators + closures	1.2a	.iter().map(|w| ...).collect(); |args| body is an inline function. Book ch. 13
todo!() + TDD	1.2a	Placeholder that compiles and panics when run; write tests first.
impl blocks, methods	1.2b	Methods live in impl Type { ... }; Self = the type. Book ch. 5.3
&self vs &mut self	1.2b	Read-only vs mutating methods, checked at compile time. Book ch. 5.3
Private fields (encapsulation)	1.2b	order has no pub, so callers must use focus / remove, which keep the list free of duplicates.
Default	1.2b	#[derive(Default)] + Self::default() gives an empty value; satisfies clippy's new_without_default.
Slices (&[T], &mut [T])	1.2b	A borrowed view into a Vec; cheap to return, no copying. Book ch. 4.3
retain, position, sort_by_key, unwrap_or	1.2b	Keep matching items; find an index; stable sort by key; fallback value for None.
into_iter() vs iter()	1.3a	into_iter() consumes the collection and yields owned items; iter() only borrows them. Book ch. 13.2
Enum variants as functions	1.3a	.map(Slice::App) = .map(|g| Slice::App(g)).
split_off, early return, mut parameters	1.3a	Cut a Vec in two; leave a function early; let a function change a value it owns.
Ranges, matches!	1.3a	1..=n includes n, 1..n doesn't; matches!(x, Pattern) → bool, _ = anything.
Modular arithmetic (%)	1.3b	(i + 1) % len wraps forward; (i + len - 1) % len wraps backward without going below 0.
if as an expression	1.3b	let x = if cond { 1 } else { 0 }; Book ch. 3.5
Vec::get	1.3b	Returns Option<&T> instead of panicking like v[i] on a bad index.
checked_sub, match guards	1.3b	checked_sub returns None on underflow; Some(i) if i < len => adds a condition to a match arm. Book ch. 19.2
Traits	1.4	trait X { fn ...; } = a contract; impl X for Type fills it in; missing methods won't compile. Book ch. 10.2
Result<T, E>	1.4	Ok(value) / Err(error); no exceptions. Book ch. 9.2
? operator	1.4	Returns the error early, otherwise unwraps the Ok value. Tests can return Result<(), E> to use it. Book ch. 9.2
thiserror	1.4	#[derive(thiserror::Error)] + #[error("...")] writes the Display message for an error enum. https://docs.rs/thiserror
&'static str, lifetimes	1.4	Text that lives for the whole program (string literals). Book ch. 10.3
Generics with trait bounds	1.4	fn f<B: WindowBackend>(b: &B): one copy per concrete type, chosen at compile time. Book ch. 10.1
Trait objects, Box<dyn Trait>	1.4	Type chosen at runtime; Box puts it on the heap because its size isn't known at compile time. Book ch. 18.2
any, unwrap_err	1.4	any = at least one item matches; unwrap_err gets the error out (tests only).
Path dependencies	1.4	{ path = "crates/core" } uses a local crate instead of crates.io.
map_err + impl Trait arguments	1.5	map_err(conn_err) converts a library's error into ours so ? works; fn f(e: impl Display) accepts any displayable type. Book ch. 9.2, 10.2
From / TryFrom	1.5	u64::from(u32) can't fail; u32::try_from(u64) returns a Result because it can. https://doc.rust-lang.org/std/convert/
Importing a trait for its methods (as _)	1.5	use ...::ConnectionExt as _; adds methods like get_property without importing the name.
ok_or_else, copied, filter on Option	1.5	Turn None into an error; copy a &u32 into a u32; keep Some only if a condition holds.
Byte strings, from_utf8_lossy	1.5	b"text" is &[u8]; String::from_utf8_lossy turns bytes into text without crashing.
Cargo examples, main returning Result	1.5	examples/x.rs run with cargo run --example x; fn main() -> Result<(), Box<dyn Error>> lets ? work in main.
if let, enumerate, format alignment	1.5	if let Some(x) = ... handles one case; .enumerate() gives (index, item); {:>10} / {:<24} align columns.
External macros (atom_manager!)	1.5	Crates can provide macros that generate code (here, a struct of X11 atoms).
Threads (thread::spawn, move closures)	1.6	Runs code at the same time; move hands ownership of captured values to the new thread. Book ch. 16.1
Channels (std::sync::mpsc)	1.6	let (tx, rx) = mpsc::channel(); — tx.send(x) on one thread, rx.recv() / for x in rx on another; ends when all senders are dropped. Book ch. 16.2
Taking self by value	1.6	fn watch(self, ...) consumes the struct, so the thread owns the watcher connection.
let ... else	1.6	let Ok(x) = f() else { return }; binds on match, otherwise the else block must leave (return / continue).
Builder-style methods	1.6	fn with_events(mut self, ...) -> Self lets you chain MockBackend::new(..).with_events(..).
let _ =, chain, join	1.6	Deliberately ignore a result; join two iterators end to end; glue strings with a separator.
Path / PathBuf	1.7	Borrowed vs owned file path (like &str / String); join, file_stem, extension, is_file, is_absolute, display(). https://doc.rust-lang.org/std/path/
File I/O (std::fs)	1.7	read_dir, read_to_string, write, create_dir_all, remove_dir_all; all return Result. Book ch. 12.2
Environment variables (std::env)	1.7	env::var (text) / env::var_os (any bytes); unwrap_or_else for a default.
HashSet	1.7	Set of unique values; insert returns false for a duplicate, used with retain to dedupe. Book ch. 8
? on Option	1.7	Returns None early, just like ? returns Err early on a Result.
max_by_key with tuple keys	1.7	Tuples compare left to right: (score, !no_display) = best score, then tie-break.
then / then_some, is_some_and, as_deref	1.7	bool → Option; check inside an Option; Option<String> → Option<&str>.
flat_map, filter_map, split_once, rsplit	1.7	Flatten nested lists; map and drop Nones; split key=value; split from the end.
Temporaries and borrows	1.7	A function returning a borrow of its input needs that input stored in a variable first (error E0716 otherwise).
String continuation \	1.7	"\ at a line end continues the string without the newline.
C library bindings (gtk4 crate)	1.8	Rust crates that call a C library; need the system -dev package to build (libgtk-4-dev). https://gtk-rs.org/gtk4-rs/stable/latest/book/
Renaming a dependency (package = ...)	1.8	gtk = { package = "gtk4", ... } lets code use gtk:: instead of gtk4::.
[dev-dependencies]	1.8	Only for tests and examples; keeps the library free of X11.
Preludes (use gtk::prelude::*)	1.8	Imports all of a crate's traits at once, so their methods become available.
GTK builders, event loop, connect_activate	1.8	X::builder().prop(..).build(); app.run() runs until quit; closures registered with connect_* are called by GTK.
move closures stored by a library	1.8	set_draw_func(move |..| ..) may run many times later, so it must own what it uses (here Copy values).
upcast() and widget inheritance	1.8	Every Overlay is a Widget; upcast() converts to the general type.
Floats: f64, as f64, f64::from, tolerance compares	1.8	No automatic number conversions; never compare floats with == in tests.
cairo drawing with Result	1.8	arc, arc_negative, close_path, fill()?, show_text()?; errors bubble up with ? and are printed, not panicked.
Rc (shared ownership)	1.9	Rc::clone(&x) adds an owner (no data copy); freed when the last owner drops. Single-thread only. Book ch. 15.4
Cell (interior mutability for Copy values)	1.9	.set() / .get() through a shared &; used for the selected slice. Book ch. 15.5
RefCell (interior mutability, runtime borrow checks)	1.9	.borrow() / .borrow_mut(); breaking the rules panics at runtime, so keep borrows short. Rc<State> + RefCell fields = shared mutable state for callbacks. Book ch. 15.5
Or-patterns (A | B) and tuple match	1.9	Key::Return | Key::KP_Enter =>; match (a, b) { (Some(..), Some(..)) if .. => .. }.
Let chains (if let .. && let ..)	1.9	Edition 2024: join several if lets with && instead of nesting.
GTK event controllers, Propagation, queue_draw	1.9	EventControllerKey::connect_key_pressed/released; return Stop when the key was handled; queue_draw() asks GTK to repaint.
Struct wrapping widgets (cheap Clone)	1.9	GTK widgets are reference-counted, so a struct of widget handles can #[derive(Clone)] cheaply.
serde (Serialize / Deserialize, DeserializeOwned)	1.10	#[derive(Serialize, Deserialize)] + serde_json::to_string / from_str. https://serde.rs
Generic functions with trait bounds (encode<T: Serialize>)	1.10	One function for every serializable type. Book ch. 10.1
Generic structs (Daemon<B>, impl<B: WindowBackend>)	1.10	Same code for the real and the mock backend; tested without X11. Book ch. 10.1
async / await, #[tokio::main]	1.10	async fn can pause at .await while waiting; tokio runs async code. https://tokio.rs/tokio/tutorial
tokio::select!	1.10	Waits for whichever future finishes first (new connection vs Ctrl+C).
Arc + Mutex	1.10	Thread-safe versions of Rc + RefCell; lock() returns a Result (poisoning); drop the guard before .await. Book ch. 16.3
Unix sockets (tokio::net::UnixListener, std::os::unix::net::UnixStream)	1.10	Local client/server communication through a socket file.
anyhow (Context, bail!, {:#})	1.10	Error handling for binaries: add context, return early, print the full chain. https://docs.rs/anyhow
type aliases, turbofish, .. in patterns	1.10	type Shared = Arc<Mutex<..>>; .collect::<Vec<_>>(); Status { apps, .. } ignores other fields.
ExitCode, as_deref on Option<String>	1.10	main returns an exit code (0 / 1 / 2); Option<String> → Option<&str> to match on text.
mod in a binary crate	1.10	mod state; in main.rs loads src/state.rs, same as in a library.
Two event loops (GTK + tokio)	1.11	GTK on the main thread, tokio runtime built with runtime::Builder on another thread; async_channel between them; glib::spawn_future_local runs async code on GTK's loop.
self: &Rc<Self> receivers	1.11	A method called on an Rc<T> can hand Rc::clone(self) to callbacks.
Temporaries and lock scope	1.11	let x = lock(d)?.wheel(); drops the guard at ;, before the next .await. MutexGuard<'_, T> = guard tied to the borrow.
Take out of a RefCell before calling back into GTK	1.11	let open = cell.borrow_mut().take(); then use open, so close handlers can borrow the cell again without a panic.
Downcasting GObjects (and_downcast::<X11Surface>())	1.11	Runtime check of the concrete type; None when not on X11.
GTK app lifetime (hold(), NON_UNIQUE, run_with_args)	1.11	Keep running with no windows; skip D-Bus uniqueness; don't pass our CLI args to GTK.
Enum variants with named fields	1.11	UiCommand::Show { wheel, requested }, unpacked by name in match.
Instant, Duration, glib::timeout_add_local	1.11	Monotonic clock for timings; repeat a closure every N ms on GTK's loop, ControlFlow::Continue / Break.
Bash scripting (set -euo pipefail, arrays, nohup … &)	1.11	Stop on the first error; loop over a list of keys; start a background process that survives the terminal.
Cargo profiles ([profile.release])	1.12	lto, codegen-units = 1, strip: slower build, smaller and faster binary. https://doc.rust-lang.org/cargo/reference/profiles.html
Semantic versioning + changelogs	1.12	MAJOR.MINOR.PATCH, 0.x = early; Keep a Changelog sections (Added / Changed / Fixed). https://semver.org
Annotated git tags	1.12	git tag -a v0.1.0 -m ".." + git push origin v0.1.0; a release points at a tag; never move a tag after a public release.
Release workflows (GitHub Actions)	1.12	on: push: tags: ["v*"], permissions: contents: write, GITHUB_REF_NAME, package + checksum, softprops/action-gh-release.
bool::then	Polish	(!value.is_empty()).then(|| value.to_string()) turns a bool into Option<T>, running the closure only when true.
Function pointers as map callbacks (str::to_owned)	Polish	.map(str::to_owned) converts Option<&str> to Option<String> without writing a closure |s| s.to_owned().
Trait method disambiguation (Trait::method(&x))	Polish	When two traits in scope define the same method name (e.g. NativeExt::realize and WidgetExt::realize), call Trait::method(&value) to pick one explicitly.
glib::idle_add_local_once	Polish	Schedules a one-shot FnOnce closure to run on the GTK main loop once current events/layout finish (used to close the invisible pre-warm window after it maps).
#[serde(default)]	2.1	Tells serde to fill missing fields from Default::default() when deserializing partial or empty config files.
Custom Deserialize + serde::de::Error::custom	2.1	Implement Deserialize for a type (Color) to parse a string ("#rrggbb") into a typed struct and turn parse failures into serde errors.
FromStr trait & u8::from_str_radix	2.1	Standard trait for parsing strings (s.parse::<Color>()); from_str_radix(..., 16) parses hexadecimal digits into a u8.
#[source] in thiserror	2.1	Marks a field in an error variant as the underlying cause for Error::source().
#[serde(alias = "...")]	2.2	Lets serde accept an alternative field name in TOML (e.g. `selected` as an alias for `slice_selected`) without breaking existing configs.
#[error(transparent)]	2.2	In thiserror, delegates Display and Error::source directly to the wrapped error (ConfigError::Theme wraps ThemeError without repeating its message).
cairo::Context::fill_preserve + stroke	2.2	fill_preserve() paints inside a path without clearing it, so stroke() can draw a border around the exact same shape right afterwards.
Trait objects vs generics (Box<dyn Trait + Send> vs <B: Trait>)	2.3a	Generics pick one concrete type at compile time (zero overhead, e.g. Daemon<MockBackend> in tests); trait objects pick the concrete type at runtime via a vtable pointer (Box<dyn WindowBackend + Send> for X11 vs wlroots).
?Sized & blanket impl for Box<B>	2.3a	impl<B: WindowBackend + ?Sized> WindowBackend for Box<B> lets Box<dyn WindowBackend + Send> satisfy B: WindowBackend (dyn Trait is unsized, so ?Sized relaxes the default Sized bound).
Boxing large enum variants (clippy::large_enum_variant)	2.3a	Placement::X11(Box<X11Backend>) shrinks the enum from ~536 bytes down to pointer size so the Wayland variant doesn't waste stack space.
wayland-client Dispatch & event_created_child!	2.3b	wayland-client 0.31 routes protocol events to Dispatch<Proxy, UserData> impls on a queue state struct; event_created_child! declares child objects created by the compositor (toplevel handles).
slice::as_chunks::<N>()	2.3b	Splits a &[u8] into (&[[u8; N]], &[u8]) with fixed-size arrays, letting u32::from_ne_bytes(*chunk) decode native-endian Wayland state arrays without bounds checks.
Optional dependencies & Cargo features (`dep:crate`, `#[cfg(feature = "...")]`)	2.3c	Marks a dependency `optional = true`, exposes a named feature (`layer-shell = ["dep:gtk4-layer-shell"]`), and compiles platform-specific code conditionally with `#[cfg(feature = "layer-shell")]` / `#[cfg(not(feature = "layer-shell"))]`.
🐛 Problems & fixes
Date	Problem	Cause	Fix
2026-12-09	VS Code settings.json invalid after adding [rust] block	Missing comma after the github.copilot.enable object	Added , between the two entries
2026-12-09	Repo on /media/pinsara/New Volume	Partition is NTFS (ntfs3)	Fresh git clone into ~/projects/wheelie (ext4); removed the old copy
2026-12-09	warning: unused dependency in backends, daemon, ui	Internal deps listed but no code uses them yet	Emptied those [dependencies] sections; deps come back at 1.4 / 1.8 / 1.10
2026-12-09	warning: unused workspace dependency in root Cargo.toml	Same lint for [workspace.dependencies]	Emptied [workspace.dependencies] (comment placeholder only)
2026-12-09	git add . failed: 'crates/core/' does not have a commit checked out	cargo new created a nested .git in crates/core	rm -rf crates/core/.git crates/core/.gitignore
2026-12-09	LICENSE-MIT missing from the 0.2 commit	File was never saved in the editor	Created it with cat > LICENSE-MIT <<'EOF' ... EOF, then git commit --amend --no-edit (safe because not yet pushed)
2026-12-10	Hints-only teaching was too hard as a first Rust project	No Rust background yet	Switched to complete code per step with simple explanations
2026-12-11	x11_list -- 1234 and -- 1 returned Error: WindowNotFound(...)	Placeholder IDs, not real window IDs	Used a real ID from the list (56623111, Eog); the window came to the front
2026-12-11	(Claude's draft) error[E0716]: temporary value dropped while borrowed in match_score	last_part(&entry.id.to_lowercase()) borrowed from a temporary String that was freed at the end of the line	Stored the lowercase string in a variable first (fixed before handing over the code)
2026-12-11	gtk4 0.11 needs a newer Rust than the workspace's MSRV 1.85	gtk4 0.11 declares rust-version = 1.92	Raised rust-version to 1.92 in the root Cargo.toml (guide updated)
2026-12-11	(Claude's draft) clippy collapsible_if error in wheel_demo	Nested if let Some(id) / if let Err(err)	Rewrote as a let chain (fixed before handing over)
2026-12-11	(Claude's draft) long window titles wrapped to 3 lines and spilled out of the hub	set_wrap(true) + set_lines(2) on the label	Removed wrapping; max_width_chars(16) + ellipsize per line (checked on Xvfb)
2026-12-11	(Claude's draft) daemon logged Broken pipe (os error 32) when a second daemon started	The second daemon's connect-probe disconnects without sending; the daemon tried to answer an empty request	serve returns early when read_line reads 0 bytes (fixed before handing over)
2026-12-11	(Claude's draft) a failed activate after Confirm was silently ignored	lock().map(|d| d.activate(id)) only reported lock errors	Match the lock result, then report activate errors separately (fixed before handing over)
2026-12-11	Wanted to try Alt+Tab without permanently changing GNOME settings	Binding needs gsettings changes	scripts/wheelie-on.sh (backs up + binds) and scripts/wheelie-off.sh (unbinds + restores)
2026-12-12	Release workflow showed "0 workflow runs" after merging	The v0.1.0 tag had not been created/pushed yet (git log showed no tag: decoration)	git tag -a v0.1.0 -m ".." on the merged main + git push origin v0.1.0; workflow ran green
2026-12-15	error[E0034]: multiple applicable items in scope for window.realize()	Both gtk::prelude::NativeExt and WidgetExt define realize()	Disambiguated with WidgetExt::realize(&window)
2026-12-15	Pre-warming with realize() only reduced debug first-open from ~66 ms to ~58 ms	realize() creates the X11 surface but skips first layout, Pango font loading, and GSK/Cairo renderer init	Changed prewarm() to present() an opacity(0.0), non-focusable wheel and close it in connect_map via glib::idle_add_local_once; release first-open dropped from 39–57 ms to 5–8 ms
2027-01-01	clippy::large_enum_variant on Placement::X11(X11Backend)	X11Backend is ~536 bytes while Placement::Wayland is 0 bytes	Boxed the X11 payload as Placement::X11(Box<X11Backend>)
2027-01-01	clippy::chunks_exact_to_as_chunks in wlroots.rs	Rust 1.100 prefers as_chunks::<4>() over chunks_exact(4)	Switched state_has_activated to bytes.as_chunks::<4>().0.iter()
2027-01-01	libgtk4-layer-shell-dev unavailable on Ubuntu 24.04 apt	Not packaged until newer Ubuntu releases (24.04 only has GTK 3 libgtk-layer-shell-dev)	Deferred 2.3c behind an optional `layer-shell` Cargo feature + building gtk4-layer-shell from source in CI/release
2027-01-02	CI failed building gtk4-layer-shell: Could not execute Vala compiler: valac	gtk4-layer-shell v1.3.0 defaults smoke-tests=true and vapi=true, so examples/meson.build still ran even with -Dexamples=false	Added -Dvapi=false -Dsmoke-tests=false -Ddocs=false to meson setup in CI, release workflow, and README
📓 Session log
2027-01-02: Steps 2.3c + 2.3d (gtk4-layer-shell overlay + Sway/Hyprland docs & testing checklist)
Branch feat/2.3-wlroots: added gtk4-layer-shell = "0.8" (0.8.1, MSRV 1.85, gtk4 0.11) behind optional `layer-shell` feature in wheelie-daemon. Implemented Wayland Overlay layer placement (centred, KeyboardMode::Exclusive for direct Alt key-release without polling) and non-interactive Overlay prewarm in crates/daemon/src/placement.rs; logged one-time startup hint if running Wayland without the feature. Updated .github/workflows/ci.yml and release.yml to build gtk4-layer-shell v1.3.0 from source on ubuntu-24.04 and test/build with `--features layer-shell`. Updated README.md (Supported desktops, runtime requirements, Sway & Hyprland configs, Wayland limitations), created docs/TESTING.md checklists for X11/Sway/Hyprland, and updated PROJECT_GUIDE.md + PROGRESS.md.
2027-01-01: Steps 2.3a + 2.3b (backend-agnostic daemon + wlroots backend)
Branch feat/2.3-wlroots: discovered libgtk4-layer-shell-dev is not in Ubuntu 24.04 apt, so agreed to implement 2.3a + 2.3b first and gate 2.3c behind an optional `layer-shell` feature. (2.3a) Added blanket impl WindowBackend for Box<B: ?Sized>, moved X11-only pointer/placement into crates/daemon/src/placement.rs (Placement::X11(Box<X11Backend>) / Placement::Wayland), switched daemon to Box<dyn WindowBackend + Send>, and added --backend x11|wlroots + WAYLAND_DISPLAY auto-detection (+3 daemon tests). (2.3b) Added wayland-client 0.31.15 + wayland-protocols-wlr 0.3.12, implemented WlrootsBackend (zwlr_foreign_toplevel_manager_v1, monotonic u64 WindowId, background blocking_dispatch thread, pure WindowTracker + 4 unit tests), added examples/wlr_list.rs, and wired WlrootsBackend into daemon startup. 90 tests passing.
2027-01-01: Step 2.2 Themes (dark, light, gta)
Branch feat/2.2-themes: added crates/core/src/theme.rs (Theme struct with slice/slice_empty/selected/outline/hub/text/opacity/font_size, built-in dark, light, and original gta themes, Theme::from_name, Theme::with_overrides, 3 unit tests). Added top-level `theme = "dark"` to Config, switched ColorsConfig fields to Option<Color> (adding outline + selected alias), added Config::resolved_theme() + theme validation (+3 tests in config.rs, 83 total). Updated crates/ui CSS and Cairo drawing to read every colour, opacity, and font size from Theme and stroke thin 1.5 px slice/hub outlines via fill_preserve() + stroke(). Wired resolved Theme through daemon and wheel_demo, updated wheelie config check output, docs/config.example.toml, README Themes section, PROJECT_GUIDE.md, and PROGRESS.md.
2026-12-16: Step 2.1 TOML config
Branch feat/2.1-config: added toml = "0.8" (0.8.23) to workspace + core and thiserror to core + ui. Built crates/core/src/config.rs (Config with keys/wheel/colors/animation sections, #[serde(default)], Color #rrggbb/#rrggbbaa parsing, config_path(), validation, 7 unit tests). Added KeyMap + KeyError in crates/ui/src/keys.rs (gdk::Key::from_name, 3 new tests), config-driven radius/colours + cubic ease-out open animation in crates/ui/src/wheel.rs (1 new test), and `wheelie config check [path]` in crates/ui/src/main.rs. Wired daemon startup config loading with clear stderr fallback to defaults and animation timer (0 = disabled). Added docs/config.example.toml, README Configuration section, and updated PROJECT_GUIDE.md + PROGRESS.md.
2026-12-15: Pre-2.1 polish (friendly names, GTK pre-warm, optional autostart)
Branch chore/polish-before-2.1: (1) Added DesktopEntry.name + IconFinder::name() to read Name= from .desktop files and show friendly names in the hub (with fallback to app_id) plus unit tests in icons.rs and daemon/src/ui.rs (66 tests). (2) Added Ui::prewarm() on daemon startup (invisible non-focusable wheel closed via idle_add_local_once on map); measured release first-open dropping from 39–57 ms (avg 47 ms) to 5–8 ms (avg 6.7 ms), and debug from 60–72 ms to 8–9 ms. (3) Added autostart .desktop creation (with env GSK_RENDERER=cairo and optional --no-autostart) to scripts/wheelie-on.sh and removal to wheelie-off.sh, verified in an isolated XDG/keyfile sandbox. (4) Updated docs/PROJECT_GUIDE.md (Phase 1 done, v0.1.0) and docs/PROGRESS.md.
2026-12-11 → 12-12: Step 1.12 release v0.1.0 (Phase 1 complete)
1.12a: release profile (lto, codegen-units = 1, strip) → 370K / 866K binaries; scripts find binaries in target/release or bin/; README rewritten for a real release (features, install, commands, known limitations); CHANGELOG.md
1.12b: demo GIF in the README; .github/workflows/release.yml (tag-triggered test + build + package + publish); PR #12 merged; first workflow page showed 0 runs because the tag wasn't pushed yet → tagged v0.1.0 on f1e0214 and pushed; Release run green; GitHub release v0.1.0 published with tarball + SHA-256
Phase 1 (MVP) complete.
Next: guide tracker update; optional quick polish; then Phase 2, step 2.1 TOML config
2026-12-11: Step 1.11 wire everything (MVP)
1.11a: backends gained Pointer, pointer() and place_and_focus(); daemon restructured into GTK (main thread) + tokio server thread + X11 watcher thread; Show hands a Wheel to GTK, which opens the wheel centred on the monitor under the pointer and focused; show-while-open = next; 3 placement tests (daemon 8)
1.11b: release-Alt-to-switch via a 25 ms Alt poll while the wheel is open; open-time logging; scripts/wheelie-on.sh / wheelie-off.sh to bind/unbind Alt+Tab and start/stop the daemon safely
Answered resource question: idle CPU 0, ~25 MB private memory with the cairo renderer
MVP demo passed on the laptop: Alt+Tab → wheel in 12–24 ms (avg ~16 ms) → release Alt switches
64 tests passing (29 core + 21 backends + 8 daemon + 6 ui); fmt and clippy clean
Next: step 1.12 release v0.1.0
2026-12-11: Step 1.10 daemon + socket + CLI
Added serde, serde_json (to core), tokio, anyhow (to the daemon)
core: new ipc.rs protocol (Request, Response, socket_path, encode, decode; 5 tests)
daemon: state.rs (generic Daemon<B>, 5 tests with MockBackend) + main.rs (tokio current-thread, Unix socket, select! on Ctrl+C, watcher thread with Arc<Mutex<..>>, single-instance check)
ui: wheelie CLI replaces the hello-world main.rs (show / status / quit, exit codes)
Scope: show prints the wheel order in the daemon; the GTK wheel moves into the daemon in 1.11
Live test passed: status in MRU order, show printed in the daemon, second daemon refused, quit stops it, CLI reports when the daemon isn't running
61 tests passing (29 core + 21 backends + 5 daemon + 6 ui); fmt and clippy clean
Next: step 1.11 wire everything (Alt+Tab → wheel → switch)
2026-12-11: Step 1.9 keyboard handling
Workflow change: full PROGRESS.md only pasted on "end session"; the project copy is updated after each step
core Wheel: per-app window index, selected_window, window_position, cycle_window; 3 new tests (24 in core)
ui: new keys.rs (KeyAction, on_press, on_release, 3 tests); wheel_widget() → WheelWidget struct with show_selection (Rc<Cell> + queue_draw); hub label ellipsizes per line
wheel_demo is now interactive: Rc<State> with RefCell<Wheel> / RefCell<X11Backend>, EventControllerKey, Confirm closes the wheel and activates the chosen window
Live test passed: Tab/Shift+Tab, 1–8, ` cycling ("1/2" / "2/2"), Enter, Alt release, Esc
52 tests passing (24 core + 21 backends + 6 ui + 1 template in daemon/ui bins counted as 0); fmt and clippy clean
Next: step 1.10 daemon + socket + CLI
2026-12-11: Step 1.8 GTK4 wheel
Installed libgtk-4-dev (GTK 4.14.5); raised MSRV to 1.92 for gtk4 0.11
Added gtk (renamed gtk4 0.11.5) and wheelie-backends to the workspace; wheelie-ui now depends on wheelie-core + gtk, with wheelie-backends as a dev-dependency
CI: new "Install GTK 4" step before the cargo steps
New crates/ui/src/geometry.rs (3 tests) and crates/ui/src/wheel.rs (cairo slices + icon layer + hub label + transparent CSS); template code removed from lib.rs
New examples/wheel_demo.rs: builds the wheel from real windows and icons
Live test passed: wheel shows VS Code / Firefox / Terminal icons, Firefox (slice 2) highlighted with its name in the hub, transparent background. Window appears at the top-left (to fix later).
45 tests passing (21 core + 21 backends + 3 ui); fmt and clippy clean
Next: step 1.9 keyboard handling
2026-12-11: Step 1.7 icon lookup
New crates/backends/src/icons.rs: IconFinder scans .desktop files once, matches app IDs with a score (StartupWMClass > file name > Icon > loose last-part match, NoDisplay tie-break), resolves Icon= via absolute path, hicolor/Yaru/Adwaita themes, then /usr/share/pixmaps
8 new tests, including a real file-I/O test on a fake data folder in the temp dir
New examples/x11_icons.rs
Live test passed: VS Code, Firefox (snap) and Terminal all got the right .desktop file and icon
42 tests passing (21 core + 21 backends); fmt and clippy clean
Next: step 1.8 GTK4 wheel
2026-12-11: Step 1.6 live window events
Decided on std threads + mpsc channels for events (tokio later at 1.10)
Added WindowEvent and subscribe() to the WindowBackend trait
MockBackend: events field, with_events builder, subscribe replays them; 2 new tests (events in order; events keep MruList correct)
X11Backend: active_window, watch (runs on its own thread with a second connection), subscribe, diff_clients; 2 new tests
New examples/x11_watch.rs: live event log with the MRU order after each event
Live test passed: focus switching reorders MRU; opening and closing a VS Code window reported opened / closed
34 tests passing (21 core + 13 backends); fmt and clippy clean
Next: step 1.7 icon lookup
2026-12-11: Step 1.5 X11 backend
Checked the session is Xorg ($XDG_SESSION_TYPE = x11)
Added x11rb = "0.14" (0.14.0) to the root and to wheelie-backends
New crates/backends/src/x11.rs: X11Backend::connect, window listing from _NET_CLIENT_LIST_STACKING with type/skip-taskbar filtering, WM_CLASS → app ID, _NET_WM_NAME / WM_NAME → title, _NET_WM_DESKTOP → workspace; activate / close via EWMH client messages; 3 tests for the pure helpers
New examples/x11_list.rs: prints windows, a wheel preview, and focuses a window by ID
Real desktop test passed: 4 windows listed (VS Code, Firefox, Eog, Terminal), correct wheel preview, focusing Eog by ID worked
30 tests passing (21 core + 9 backends); fmt and clippy clean
Next: step 1.6 live window events
2026-12-11: Step 1.4 backend trait
Added the first real dependencies: wheelie-core (path) and thiserror (2.0.21) in the root and in wheelie-backends
Replaced the template in crates/backends/src/lib.rs with the WindowBackend trait and BackendError
New mock.rs with MockBackend; 6 tests, including generics vs Box<dyn> and a full list → group → slices → wheel → activate pipeline
27 tests passing (21 core + 6 backends); build warning-free; fmt and clippy clean
Next: step 1.5 X11 backend
2026-12-11: Step 1.3 slices + navigation
Split step 1.3 into 1.3a and 1.3b
1.3a: new module slices.rs with assign_slices (8 apps max; 9+ → 7 apps + More); 5 tests covering 0, 1, 8, 9 and 12 apps
1.3b: new module wheel.rs with Wheel (select_next, select_prev, select_number, selected), opens on the previous app; 7 tests
21 tests passing; fmt and clippy clean
Next: step 1.4 WindowBackend trait
2026-12-10: Step 1.2 grouping + MRU
Switched the workflow: Claude now gives complete code with simple explanations (project instructions + guide section 6 updated)
Split step 1.2 into 1.2a and 1.2b
1.2a: new module group.rs with group_by_app (a Vec + HashMap index keeps MRU order); 4 tests written first with todo!()
1.2b: new module mru.rs with MruList (focus, remove, ids, sort); 5 tests
9 tests passing; fmt and clippy clean
Next: step 1.3 slice assignment + navigation
2026-12-10: Step 1.1 core types
Branched feat/1.1-core-types from main
Replaced the template in crates/core/src/lib.rs with SLICE_COUNT, WindowId, Window, AppGroup and Slice, all documented; added #![warn(missing_docs)]
fmt, clippy (-D warnings), build and test all clean (core now has 0 tests; real tests start in 1.2)
Next: step 1.2 grouping + MRU ordering
2026-12-09 → 12-10: Phase 0 setup
0.1: Rust 1.100.1 already installed; added rust-analyzer component, VS Code extensions and format-on-save; verified with a throwaway hello-rust project
Moved the repo from NTFS to ~/projects/wheelie (ext4)
0.2: created the workspace (edition 2024, resolver 3, MSRV 1.85, unsafe_code = "forbid"), crates wheelie-core, wheelie-backends, wheelie-daemon, wheelie-ui (+ wheelie bin); fixed cargo's unused-dependency warnings; removed a nested .git; dual license; committed 530151f and merged the PR
0.3: added .github/workflows/ci.yml (fmt, clippy, test) and the README CI badge; first CI run green. Phase 0 complete.
Updated the guide: edition 2024, wheelie- package names, ext4 location, add-dependencies-when-used rule
Next: step 1.1 core types
2026-12-09: Planning
Finalised the idea, name (Wheelie), controls, architecture and roadmap
Created the GitHub repo and README; set up the Claude project
Next: step 0.1 Install Rust