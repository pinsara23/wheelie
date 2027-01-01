# Wheelie 🎡

[![CI](https://github.com/pinsara23/wheelie/actions/workflows/ci.yml/badge.svg)](https://github.com/pinsara23/wheelie/actions/workflows/ci.yml)

> A GTA V weapon-wheel style window switcher for Linux, written in Rust.

![Wheelie demo: holding Alt+Tab opens a radial wheel of app icons](docs/demo.gif)

Hold a key combo, tap through a radial wheel of your open apps (with their real icons), release to switch. Fast, keyboard-only, and built to work across Linux desktops.

> **Status:** Works on **X11** sessions (tested on Ubuntu 24.04, GNOME on Xorg) and **wlroots Wayland** compositors (Sway, Hyprland). KDE and GNOME Wayland support are planned.

---

## Why?

`Alt+Tab` gives you a flat list that reshuffles every time. Wheelie puts your apps on a **wheel with fixed directions**. Your most-used apps always sit in the same spot, so switching becomes muscle memory, just like picking a weapon in GTA.

```
              [ 1 ]
        [ 8 ]       [ 2 ]

    [ 7 ]   ( Firefox )   [ 3 ]
            "GitHub - …"
        [ 6 ]       [ 4 ]
              [ 5 ]
```


## Features

### In v0.1.0
- 🎯 **Radial wheel of 8 slices**, one per app, showing the app's real icon
- ⌨️ **Keyboard-only, Alt+Tab style**: hold, tap to move, release to switch
- 🗂️ **App grouping**: multiple windows of the same app share one slice; `` ` `` cycles through them
- 🕑 **Most-recently-used order**: your previous app is always one tap away
- ⚡ **Instant**: a background daemon keeps everything ready; the wheel appears in ~15 ms
- 🖥️ **Multi-monitor aware**: opens on the monitor under your mouse

### Later
- ➕ **"More…" ring** for when more than 8 apps are open (the slice exists, the second ring doesn't yet)
- 🎨 Themes and a TOML config (keys, colours, size, animation speed)
- 🖼️ Live window thumbnail in the centre hub
- 🔎 Type-to-filter
- 📌 Pinned favourites that launch the app if it isn't open
- 🎮 Gamepad support

## Controls

| Action | Keys |
|---|---|
| Open the wheel | Hold `Alt` and press `Tab` |
| Next app (clockwise) | `Tab` (keep holding `Alt`) |
| Previous app | `Shift+Tab` |
| Cycle windows of the same app | `` ` `` (backtick) |
| Jump to slice | `1`–`8` |
| Switch to selected window | Release `Alt` |
| Cancel | `Esc` |

`scripts/wheelie-on.sh` frees `Alt+Tab` from GNOME's own switcher and binds it to Wheelie; `scripts/wheelie-off.sh` puts everything back. Custom keys come with the config file in a later release.

## Supported desktops

| Desktop | Backend | Status |
|---|---|---|
| Any X11 session (incl. Ubuntu "on Xorg") | `x11rb` (EWMH) | ✅ Supported (tested on GNOME / Xorg) |
| Sway, Hyprland, other wlroots compositors | `zwlr_foreign_toplevel_manager_v1` + `gtk4-layer-shell` | ✅ Supported (in Phase 2) |
| KDE Plasma (Wayland) | KWin script + D-Bus | 📋 Planned |
| GNOME (Wayland) | GNOME Shell extension + D-Bus | 📋 Planned |

## Architecture

Wheelie is a Cargo workspace with four crates:

```
wheelie/
├── crates/
│   ├── core/       # Wheel geometry, selection, app grouping, MRU order, config (no desktop code)
│   ├── backends/   # `WindowBackend` trait + one implementation per desktop
│   ├── daemon/     # Background service: tracks windows, caches icons, serves requests
│   └── ui/         # GTK4 overlay wheel + `wheelie` CLI
└── Cargo.toml
```

```
 key combo ──▶ wheelie CLI ──(Unix socket)──▶ daemon ──▶ WindowBackend (X11 / Wayland / …)
                                                 │
                                                 └──▶ GTK4 wheel overlay ──▶ activate window
```

- **Backends** all implement one trait: list windows, activate, close, and watch for changes. Adding a new desktop means adding one implementation.
- **Icons** are resolved from the window's app ID → its `.desktop` file → your icon theme, with fallbacks.
- **UI** is GTK4 (`gtk4-rs`), using `gtk4-layer-shell` on Wayland compositors that support it.

## Roadmap

- [x] **Phase 1, MVP:** `core` + X11 backend + GTK4 wheel with icons, grouping and MRU order (v0.1.0)- [ ] **Phase 2:** wlroots (Sway/Hyprland) + KDE backends, TOML config, themes
- [ ] **Phase 3:** GNOME extension, live thumbnails, type-to-filter, pinned apps
- [ ] **Phase 4:** Packaging (`.deb`, AUR, Flatpak), docs and demo GIF

## Install

Wheelie supports **X11** (including "Ubuntu on Xorg") and **wlroots Wayland** compositors (**Sway**, **Hyprland**).

### Runtime requirements

- **GTK 4** (`libgtk-4-1` on Debian/Ubuntu, `gtk4` on Fedora/Arch — installed by default on Ubuntu 24.04)
- **GTK 4 Layer Shell** (required for the Wayland overlay; optional on X11):
  - Ubuntu 24.10+ / Debian Trixie+: `sudo apt install libgtk4-layer-shell0` (build: `libgtk4-layer-shell-dev`)
  - Fedora: `sudo dnf install gtk4-layer-shell` (build: `gtk4-layer-shell-devel`)
  - Arch: `sudo pacman -S gtk4-layer-shell`
  - Ubuntu 24.04 LTS: `libgtk4-layer-shell-dev` is not yet in apt — build from source once:

    ```bash
    sudo apt install meson ninja-build libwayland-dev wayland-protocols libgtk-4-dev
    git clone --depth 1 --branch v1.3.0 https://github.com/wmww/gtk4-layer-shell.git /tmp/gtk4-layer-shell
    meson setup /tmp/gtk4-layer-shell/build /tmp/gtk4-layer-shell -Dintrospection=false -Dvapi=false -Dtests=false -Dsmoke-tests=false -Dexamples=false -Ddocs=false
    ninja -C /tmp/gtk4-layer-shell/build
    sudo ninja -C /tmp/gtk4-layer-shell/build install
    sudo ldconfig
    ```

### From a release (Ubuntu 24.04 or newer, x86_64)

1. Download `wheelie-v0.1.0-x86_64-linux.tar.gz` from the [Releases](https://github.com/pinsara23/wheelie/releases) page.
2. Unpack it and turn Wheelie on (GNOME on Xorg):

   ```bash
   tar xzf wheelie-v0.1.0-x86_64-linux.tar.gz
   cd wheelie-v0.1.0
   ./scripts/wheelie-on.sh
   ```

3. Hold `Alt` and press `Tab`. To go back to GNOME's switcher: `./scripts/wheelie-off.sh`.

### From source

```bash
sudo apt install build-essential pkg-config libgtk-4-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

git clone https://github.com/pinsara23/wheelie.git
cd wheelie

# X11 (GNOME on Xorg): builds in release mode, starts daemon, binds Alt+Tab
./scripts/wheelie-on.sh

# Wayland (Sway / Hyprland, once gtk4-layer-shell is installed):
cargo build --release -p wheelie-ui
cargo build --release -p wheelie-daemon --features layer-shell
```

Run the tests with `cargo test --workspace` (and `cargo test -p wheelie-daemon --features layer-shell` when `gtk4-layer-shell` is installed).

### Sway (Wayland)

1. Build with `layer-shell` enabled (see above) and copy `target/release/wheelie` and `target/release/wheelie-daemon` onto your `PATH` (for example `~/.local/bin/`).
2. Add the daemon and `Alt+Tab` binding to `~/.config/sway/config`:

   ```sway
   # Start Wheelie daemon at login (auto-detects wlroots via WAYLAND_DISPLAY)
   exec GSK_RENDERER=cairo wheelie-daemon

   # Open the wheel with Alt+Tab (hold Alt, tap Tab, release Alt to switch)
   bindsym Mod1+Tab exec wheelie show
   ```

3. Reload Sway (`Super+Shift+C`). Hold `Alt`, tap `Tab`, and release `Alt` to switch.

### Hyprland (Wayland)

1. Build with `layer-shell` enabled and place `wheelie` and `wheelie-daemon` on your `PATH` (e.g. `~/.local/bin/`).
2. Add the daemon and `Alt+Tab` binding to `~/.config/hypr/hyprland.conf`:

   ```ini
   # Start Wheelie daemon at login
   exec-once = env GSK_RENDERER=cairo wheelie-daemon

   # Open the wheel with Alt+Tab
   bind = ALT, Tab, exec, wheelie show
   ```

3. Reload Hyprland. Hold `Alt`, tap `Tab`, and release `Alt` to switch.

> **Backend override:** `wheelie-daemon` auto-detects wlroots when `WAYLAND_DISPLAY` is set and falls back to X11. You can force a backend with `wheelie-daemon --backend wlroots` or `wheelie-daemon --backend x11`.

### Wayland (wlroots) known limitations

- Requires `gtk4-layer-shell` (`--features layer-shell`) for the centred `Overlay` surface and exclusive keyboard focus. Without it, the wheel opens as a normal window.
- Release-to-switch relies on the compositor delivering the `Alt` key-release event to the exclusive layer-shell overlay (Wayland does not allow polling global modifier state). If you tap and release `Alt` faster than the overlay maps, press `Enter` to confirm or `Esc` to cancel.
- `zwlr_foreign_toplevel_manager_v1` does not report workspaces, so all Wayland windows are treated as having no workspace filter.
- On multi-monitor setups, the compositor chooses which output gets the centred overlay (typically the currently focused monitor).
- The "More…" slice (9+ apps) does not open a second ring yet.

### Commands

| Command | What it does |
|---|---|
| `wheelie show` | Open the wheel (what `Alt+Tab` runs) |
| `wheelie status` | Show the daemon's backend and apps in MRU order |
| `wheelie quit` | Stop the daemon |
| `wheelie config check [path]` | Validate `config.toml` (syntax, colours, sizes, and key names) |

### Configuration

Wheelie reads optional settings from `~/.config/wheelie/config.toml` (or `$XDG_CONFIG_HOME/wheelie/config.toml`). Every section and field is optional — an empty or partial file uses defaults for anything you omit, and a broken file logs an error and falls back to defaults.

Copy [docs/config.example.toml](docs/config.example.toml) to get started:

```bash
mkdir -p ~/.config/wheelie
cp docs/config.example.toml ~/.config/wheelie/config.toml
wheelie config check
```

Available sections: top-level `theme` (`"dark"`, `"light"`, or `"gta"`), `[keys]` (GDK keysym names like `Tab`, `Escape`, `grave`), `[wheel]` (`outer_radius`, `inner_radius`, `icon_size`), `[colors]` (optional `#rrggbb` or `#rrggbbaa` overrides on top of the theme), and `[animation]` (`speed_ms`, set `0` to disable). Restart `wheelie-daemon` after editing.

#### Themes

Wheelie ships with three built-in themes:

| Theme | Look |
|---|---|
| `dark` *(default)* | Dark translucent slices with a subtle light outline and bright highlight |
| `light` | Frosted light slices with a crisp blue highlight for bright desktops |
| `gta` | Original high-contrast midnight-slate and sky-cyan radial HUD |

To try a theme, set `theme` in `~/.config/wheelie/config.toml`, validate it, and restart Wheelie:

```bash
mkdir -p ~/.config/wheelie
printf 'theme = "gta"\n' > ~/.config/wheelie/config.toml   # or "light" or "dark"
wheelie config check
./scripts/wheelie-off.sh && ./scripts/wheelie-on.sh
```

Any field under `[colors]` (`slice`, `slice_empty`, `slice_selected` / `selected`, `outline`, `hub`, `text`) overrides only that colour on top of the chosen theme:

```toml
theme = "gta"

[colors]
selected = "#f59e0bee"
outline = "#fde68a80"
```

### Known limitations (v0.1.0)

- X11 only; Wayland sessions aren't supported yet.
- The daemon doesn't start automatically at login: run `scripts/wheelie-on.sh` again after logging in (or `wheelie-off.sh` to give `Alt+Tab` back to GNOME).
- The "More…" slice (9+ apps) can be selected but doesn't open a second ring yet.
- The centre shows the app ID (e.g. `firefox_firefox`) rather than a friendly name.

## Contributing

Issues, ideas and pull requests are welcome, especially backends for desktops I can't test myself. Please run `cargo fmt` and `cargo clippy` before opening a PR.


## Author

**Pinsara Sarathchandra** · [@pinsara23](https://github.com/pinsara23)