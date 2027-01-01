# Wheelie 🎡

[![CI](https://github.com/pinsara23/wheelie/actions/workflows/ci.yml/badge.svg)](https://github.com/pinsara23/wheelie/actions/workflows/ci.yml)

> A GTA V weapon-wheel style window switcher for Linux, written in Rust.

![Wheelie demo: holding Alt+Tab opens a radial wheel of app icons](docs/demo.gif)

Hold a key combo, tap through a radial wheel of your open apps (with their real icons), release to switch. Fast, keyboard-only, and built to work across Linux desktops.

> **Status:** v0.1.0, the first release. Works on **X11** sessions (tested on Ubuntu 24.04, GNOME on Xorg). Wayland support is planned.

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

| Any X11 session (incl. Ubuntu "on Xorg") | `x11rb` (EWMH) | ✅ v0.1.0 (tested on GNOME / Xorg) |
|---|---|---|
| Any X11 session (incl. Ubuntu "on Xorg") | `x11rb` (EWMH) | 🔨 In progress (MVP) |
| Sway, Hyprland, other wlroots compositors | foreign-toplevel protocol / IPC | 📋 Planned |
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

Wheelie needs an **X11 session**. On Ubuntu, pick "Ubuntu on Xorg" from the gear icon on the login screen.

### From a release (Ubuntu 24.04 or newer, x86_64)

1. Download `wheelie-v0.1.0-x86_64-linux.tar.gz` from the [Releases](https://github.com/pinsara23/wheelie/releases) page.
2. Unpack it and turn Wheelie on:

   ```bash
   tar xzf wheelie-v0.1.0-x86_64-linux.tar.gz
   cd wheelie-v0.1.0
   ./scripts/wheelie-on.sh
   ```

3. Hold `Alt` and press `Tab`. To go back to GNOME's switcher: `./scripts/wheelie-off.sh`.

GTK 4 is needed at runtime (`libgtk-4-1`, installed by default on Ubuntu 24.04).

### From source

```bash
sudo apt install build-essential pkg-config libgtk-4-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

git clone https://github.com/pinsara23/wheelie.git
cd wheelie
./scripts/wheelie-on.sh     # builds in release mode, starts the daemon, binds Alt+Tab
```

Run the tests with `cargo test --workspace`.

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