# Wheelie 🎡

[![CI](https://github.com/pinsara23/wheelie/actions/workflows/ci.yml/badge.svg)](https://github.com/pinsara23/wheelie/actions/workflows/ci.yml)

> A GTA V weapon-wheel style window switcher for Linux, written in Rust.

Hold a key combo, tap through a radial wheel of your open apps (with their real icons), release to switch. Fast, keyboard-only, and built to work across Linux desktops.

> **Status:** 🚧 Early development (pre-alpha). Nothing is usable yet. Follow along or contribute!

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

### Planned for MVP
- 🎯 **Radial wheel of 8 slices**, one per app, showing the app's real icon
- ⌨️ **Keyboard-only, Alt+Tab style**: hold, tap to move, release to switch
- 🗂️ **App grouping**: multiple windows of the same app share one slice
- 🕑 **Most-recently-used order**: your last app is always one tap away
- ➕ **"More…" slice**: when more than 8 apps are open, slice 8 opens a second ring
- ⚡ **Instant**: a background daemon keeps windows and icons ready (target: < 50 ms to show)

### Later
- 🎨 Themes and a TOML config (colours, size, animation speed, sounds)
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

All keys are configurable. If your desktop already uses `Alt+Tab`, either disable its built-in switcher or set Wheelie to something like `Super+Tab`.

## Supported desktops

| Desktop / session | Backend | Status |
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

- [ ] **Phase 1, MVP:** `core` + X11 backend + GTK4 wheel with icons, grouping and MRU order
- [ ] **Phase 2:** wlroots (Sway/Hyprland) + KDE backends, TOML config, themes
- [ ] **Phase 3:** GNOME extension, live thumbnails, type-to-filter, pinned apps
- [ ] **Phase 4:** Packaging (`.deb`, AUR, Flatpak), docs and demo GIF

## Building from source

> Not runnable yet. These steps set up the development environment.

**Requirements (Ubuntu/Debian):**

```bash
sudo apt install build-essential pkg-config libgtk-4-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Build and test:**

```bash
git clone https://github.com/pinsara23/wheelie.git
cd wheelie
cargo build
cargo test
```

## Contributing

Issues, ideas and pull requests are welcome, especially backends for desktops I can't test myself. Please run `cargo fmt` and `cargo clippy` before opening a PR.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

## Author

**Pinsara Sarathchandra** · [@pinsara23](https://github.com/pinsara23)
