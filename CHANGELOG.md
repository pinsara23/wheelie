# Changelog

All notable changes to Wheelie are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-11

First release: a working GTA V-style radial window switcher for X11.

### Added
- Radial wheel of 8 slices with real app icons (from `.desktop` files and icon themes)
- Alt+Tab controls: Tab / Shift+Tab to move, `` ` `` to cycle an app's windows, 1–8 to jump, release Alt to switch, Esc to cancel
- Windows grouped by app, apps in most-recently-used order (tracked live from X11 focus events)
- `wheelie-daemon`: background service with a Unix socket; opens the wheel in ~15 ms
- `wheelie` command: `show`, `status`, `quit`
- Wheel centred on the monitor under the mouse
- `scripts/wheelie-on.sh` / `wheelie-off.sh` to bind Alt+Tab in GNOME and restore it

[0.1.0]: https://github.com/pinsara23/wheelie/releases/tag/v0.1.0