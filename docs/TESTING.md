# Manual Testing Checklist

Run these checklists before tagging a release or after backend/UI changes.
All automated checks should pass first:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# When libgtk4-layer-shell is installed:
cargo clippy -p wheelie-daemon --all-targets --features layer-shell -- -D warnings
cargo test -p wheelie-daemon --features layer-shell
```

---

## 1. X11 (GNOME on Xorg / EWMH)

### Setup
- Log into an X11 session (`echo "$XDG_SESSION_TYPE"` prints `x11`).
- Open at least 3 apps (e.g. Firefox, Terminal, VS Code) plus 2 windows of one app.
- Run `./scripts/wheelie-on.sh`.

### Checks
- [ ] `wheelie status` prints `backend: x11` and lists open apps in MRU order.
- [ ] First `Alt+Tab` after daemon start opens quickly (check `~/.local/state/wheelie/daemon.log` — target `< 50 ms`).
- [ ] Wheel opens centred on the monitor under the mouse cursor, with transparent background and thin slice outlines.
- [ ] Hub shows friendly app names (from `.desktop` `Name=`), falling back to `app_id` if missing.
- [ ] `Tab` moves clockwise, `Shift+Tab` moves counter-clockwise, `1`–`8` jump directly to slices.
- [ ] `` ` `` cycles windows within a multi-window app and updates the `1/2  <title>` hub line.
- [ ] Releasing `Alt` switches focus to the selected window and closes the wheel.
- [ ] `Esc` closes the wheel without switching.
- [ ] Opening or closing a window updates `wheelie status` live without restarting the daemon.
- [ ] Themes (`dark`, `light`, `gta`) and `[colors]` overrides apply after restart (`wheelie config check` passes; invalid config falls back to defaults with an error in `daemon.log`).
- [ ] `animation.speed_ms = 0` disables animation; `speed_ms = 150` animates smoothly with 0% idle CPU after closing.
- [ ] `./scripts/wheelie-off.sh` stops the daemon, removes `~/.config/autostart/wheelie-daemon.desktop`, and restores GNOME's `Alt+Tab`.

---

## 2. Sway (wlroots Wayland)

### Quick nested test from Xorg
You can test Sway inside a normal Xorg window before logging into a real Sway session:

```bash
sudo apt install sway foot
sway
```

Inside the nested Sway window, open 2–3 apps (`Super+Enter` for terminals, or launch Firefox/Nautilus) and run the checks below. Do a final pass in a real Sway session.

### Setup
- Build with layer-shell support:
  ```bash
  cargo build --release -p wheelie-ui
  cargo build --release -p wheelie-daemon --features layer-shell
  ```
- Start the daemon inside Sway:
  ```bash
  GSK_RENDERER=cairo ./target/release/wheelie-daemon
  ```
- Bind `bindsym Mod1+Tab exec /path/to/wheelie show` in `~/.config/sway/config` and reload (`Super+Shift+C`).

### Checks
- [ ] `cargo run -p wheelie-backends --example wlr_list` lists every open Sway window with monotonic IDs (`1`, `2`, …) and active window first.
- [ ] `cargo run -p wheelie-backends --example wlr_list -- <id>` focuses the chosen window.
- [ ] Daemon auto-detects wlroots (`wheelie status` prints `backend: wlroots`).
- [ ] Daemon startup pre-warm does **not** shift or flicker tiled windows.
- [ ] Holding `Alt` and tapping `Tab` opens the wheel centred on the Overlay layer above tiled/floating windows, with transparent background.
- [ ] Exclusive keyboard mode captures `Tab`, `Shift+Tab`, `` ` ``, `1`–`8`, `Enter`, and `Esc` without leaking keys to the focused app.
- [ ] Releasing `Alt` confirms and switches focus to the selected window (via key-release event, no polling).
- [ ] Opening, focusing, and closing windows updates MRU order live (`wheelie status`).
- [ ] Open time in daemon logs is `< 50 ms`; idle CPU is `0%` while the wheel is closed.
- [ ] `wheelie quit` stops the daemon cleanly and removes `$XDG_RUNTIME_DIR/wheelie.sock`.

---

## 3. Hyprland (wlroots Wayland)

### Setup
- Launch a nested or real Hyprland session.
- Build `wheelie` and `wheelie-daemon` with `--features layer-shell`.
- Add to `~/.config/hypr/hyprland.conf`:
  ```ini
  exec-once = env GSK_RENDERER=cairo /path/to/wheelie-daemon
  bind = ALT, Tab, exec, /path/to/wheelie show
  ```

### Checks
- [ ] `wlr_list` lists open Hyprland windows and `wlr_list -- <id>` focuses the target window.
- [ ] `wheelie status` prints `backend: wlroots` and live MRU order after switching windows.
- [ ] `Alt+Tab` opens the wheel centred on the `Overlay` layer (namespace `wheelie`) with transparent background and no unwanted window animations/borders interfering.
- [ ] `Tab`, `Shift+Tab`, `` ` ``, `1`–`8`, `Esc`, and releasing `Alt` all work reliably.
- [ ] Open time is `< 50 ms` and idle CPU is `0%`.
- [ ] `wheelie quit` cleanly stops the daemon.
