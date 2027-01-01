# Wheelie: Project Guide

> Living project memory for Wheelie. Read this together with `README.md`.
> Update the **Progress tracker** and **Decision log** at the end of every work session.

---

## 1. Project summary

**Wheelie** is an open-source, GTA V weapon-wheel style window switcher for Linux, written in Rust.

The user holds `Alt` and taps `Tab`. A radial wheel of up to 8 open apps (with their real icons) appears. Tapping moves the selection around the wheel, and releasing `Alt` switches to the selected app.

- **Repo:** https://github.com/pinsara23/wheelie
- **Author:** Pinsara Sarathchandra (@pinsara23)
- **License:** MIT OR Apache-2.0
- **Started:** December 2026

### Goals
1. **Learn Rust properly** by building something real, one concept at a time.
2. **Ship a polished open-source tool** that other Linux users actually install.
3. **Strong CV project:** clean architecture, tests, CI, docs, releases and a demo GIF.

### Non-goals (for now)
- Windows or macOS support
- Being a full Alt+Tab replacement with every feature of a desktop's own switcher
- Mouse-driven selection (Wheelie is keyboard-first; gamepad support may come later)

---

## 2. Locked decisions

| Area | Decision |
|---|---|
| Language | Rust (stable), **edition 2024**, MSRV 1.85 (`rust-version` in the workspace) |
| Structure | Cargo workspace: `crates/core`, `crates/backends`, `crates/daemon`, `crates/ui` |
| Package names | Prefixed with `wheelie-` (`wheelie-core`, `wheelie-backends`, `wheelie-daemon`, `wheelie-ui`) to avoid clashing with Rust's built-in `core` crate. Folders keep the short names. |
| Binaries | `wheelie` (CLI, in `wheelie-ui`) and `wheelie-daemon` |
| Shared manifest | Common fields in `[workspace.package]`, shared dependency versions (internal and third-party) in `[workspace.dependencies]`, lints in `[workspace.lints]` (`unsafe_code = "forbid"`) |
| Dependencies | A dependency is added only in the step that first uses it, both in `[workspace.dependencies]` and in the member crate, as a pair. Cargo's `unused_dependencies` and `unused_workspace_dependencies` lints warn otherwise. |
| CI | GitHub Actions (`.github/workflows/ci.yml`): `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` on PRs and pushes to `main`, Ubuntu 24.04 runner |
| UI toolkit | GTK4 via `gtk4-rs`; `gtk4-layer-shell` on Wayland compositors that support it |
| Async runtime | `tokio` |
| X11 | `x11rb` (EWMH hints) |
| IPC | Unix domain socket between the `wheelie` CLI and the daemon |
| Config | TOML at `~/.config/wheelie/config.toml` (Phase 2) |
| Wheel size | 8 slices. If more than 8 apps are open, slice 8 becomes "More…" and opens a second ring |
| Grouping | Windows of the same app share one slice |
| Order | Most-recently-used (MRU) |
| Desktop order | X11 → wlroots (Sway/Hyprland) → KDE → GNOME |
| Dev machine | Ubuntu 24.04, **Xorg session** for the MVP; repo at `~/projects/wheelie` on ext4 (not the NTFS partition) |
| License | MIT OR Apache-2.0 |

### Controls (keyboard-only)

| Action | Keys |
|---|---|
| Open the wheel | Hold `Alt`, press `Tab` |
| Next app (clockwise) | `Tab` |
| Previous app | `Shift+Tab` |
| Cycle windows of the same app | `` ` `` |
| Jump to slice | `1`–`8` |
| Switch | Release `Alt` |
| Cancel | `Esc` |

All keys will be configurable. The README tells users to disable their desktop's own Alt+Tab, or use `Super+Tab`.

---

## 3. Architecture

```
 Alt+Tab ──▶ wheelie CLI ──(Unix socket)──▶ wheelie daemon (tokio)
                                             ├── core            (wheel math, grouping, MRU)
                                             ├── window tracker  (live window list)
                                             └── icon cache      (app ID → icon)
                                                   │
                         ┌─────────────────────────┴──────────────────────┐
                         ▼                                                ▼
                GTK4 wheel overlay                              WindowBackend trait
              (draws icons, reads keys)              ┌──────────┬────────┼─────────┐
                                                     X11      wlroots    KDE      GNOME
```

### Flow when the user presses Alt+Tab
1. The shortcut runs `wheelie show`. The CLI sends a request over the socket and exits.
2. The daemon already has the window list and icons cached. `core` computes MRU order, groups by app, and assigns the 8 slices.
3. The GTK overlay opens and handles keys (Tab, Shift+Tab, `` ` ``, 1–8, Esc).
4. When `Alt` is released, the daemon calls `backend.activate(window_id)`.

### Crate responsibilities

| Folder | Package | Type | Responsibility | Depends on |
|---|---|---|---|---|
| `crates/core` | `wheelie-core` | lib | Data types (`Window`, `AppGroup`, `Slice`), grouping, MRU order, slice selection and navigation, config parsing. **No desktop or GUI code.** | (none) |
| `crates/backends` | `wheelie-backends` | lib | `WindowBackend` trait + one module per desktop (`x11`, later `wlroots`, `kde`, `gnome`). Icon lookup from `.desktop` files. | `core` (from 1.4) |
| `crates/daemon` | `wheelie-daemon` | bin (`wheelie-daemon`) | Background service: picks a backend, keeps the window list and icon cache warm, listens on the socket, shows the UI. | `core`, `backends`, `ui` (from 1.10) |
| `crates/ui` | `wheelie-ui` | lib + bin (`wheelie`) | GTK4 wheel overlay, plus the `wheelie` CLI binary (`show`, `status`, `quit`). | `core` (from 1.8) |

In code, hyphens become underscores: `use wheelie_core::...`.

### `WindowBackend` trait (what it must provide)

| Method | Purpose |
|---|---|
| `list_windows()` | Return all normal windows (ID, app ID, title, workspace) |
| `activate(id)` | Raise and focus a window |
| `close(id)` | Close a window (Phase 3 right-action) |
| `subscribe()` | Stream of events: window opened, closed, focused, title changed |

Errors use `thiserror` in libraries and `anyhow` in binaries.

### Icon lookup chain
Window app ID / `WM_CLASS` → matching `.desktop` file (`/usr/share/applications`, `~/.local/share/applications`, Flatpak and Snap dirs) → its `Icon=` value → icon theme lookup → fallback to the X11 `_NET_WM_ICON` → fallback to a generic icon.

---

## 4. Roadmap: the path to completion

Each step is small, teaches specific Rust concepts, and ends with a commit. **Do not move on until the step's "done when" passes.**

### Phase 0: Setup
| # | Step | Rust concepts | Done when |
|---|---|---|---|
| 0.1 | Install Rust (rustup, clippy, rustfmt, rust-analyzer), VS Code extension | toolchain, cargo | `rustc --version` works |
| 0.2 | Create the workspace, 4 crates, `.gitignore`, license files | packages vs crates, lib vs bin, workspace deps | `cargo build` and `cargo test` pass |
| 0.3 | GitHub Actions CI: fmt, clippy, test | (CI) | Green CI badge in README |

### Phase 1: MVP (X11)
| # | Step | Rust concepts | Done when |
|---|---|---|---|
| 1.1 | `core` types: `Window`, `AppGroup`, `Slice` | structs, enums, derive, ownership | Types compile, with doc comments |
| 1.2 | Grouping windows by app (1.2a `group_by_app`) + MRU ordering (1.2b `MruList`) | `Vec`, `HashMap`, iterators, closures, borrowing, `impl` methods | Unit tests pass |
| 1.3 | Slice assignment (8 + "More…") and Tab/Shift+Tab/1–8 navigation | pattern matching, `Option`, modular arithmetic | Unit tests cover edge cases (0, 1, 8, 9+ apps) |
| 1.4 | `WindowBackend` trait | traits, trait objects vs generics | Trait compiles, plus a mock backend for tests |
| 1.5 | X11 backend: list + activate windows | external crates, error handling (`Result`, `?`, `thiserror`) | Small test binary prints windows and can focus one |
| 1.6 | X11 event subscription (window open/close/focus) | async streams, channels | Live list updates in the terminal |
| 1.7 | Icon lookup from `.desktop` files | file I/O, `PathBuf`, `Option` chains | Correct icon path for Firefox, VS Code, Terminal |
| 1.8 | GTK4 window that draws an 8-slice wheel (add `libgtk-4-dev` install step to CI) | `gtk4-rs`, closures, `Rc<RefCell<>>` | Static wheel renders with icons |
| 1.9 | Keyboard handling: Tab, Shift+Tab, `` ` ``, 1–8, Esc, Alt release | event handlers, state machines | Selection moves and Alt release returns the choice |
| 1.10 | Daemon + Unix socket + `wheelie show` CLI | `tokio`, async/await, `serde` messages | Shortcut opens the wheel through the daemon |
| 1.11 | Wire everything: Alt+Tab → wheel → switch | integration | **MVP demo:** wheel opens in under 50 ms and switches correctly |
| 1.12 | Release `v0.1.0` + demo GIF in README | `cargo` release profile | Tagged GitHub release with binary |

### Phase 2: More desktops + config
| # | Step | Done when |
|---|---|---|
| 2.1 | TOML config (keys, size, colours, animation speed) with `serde` | Config changes apply after restart |
| 2.2 | Themes (light, dark, GTA) | Theme switch via config |
| 2.3 | wlroots backend (foreign-toplevel protocol) + layer-shell overlay | Works on Sway and Hyprland |
| 2.4 | KDE backend (KWin script + D-Bus) | Works on Plasma Wayland |
| 2.5 | Release `v0.2.0` | Tagged release |

### Phase 3: GNOME + polish
| # | Step | Done when |
|---|---|---|
| 3.1 | GNOME Shell extension (JS) + D-Bus bridge | Works on Ubuntu's default GNOME on Wayland |
| 3.2 | Live window thumbnail in the centre hub | Thumbnail shows on hover |
| 3.3 | Type-to-filter | Typing narrows the slices |
| 3.4 | Pinned favourites (launch if not open) | Pinned apps from config |
| 3.5 | Release `v0.3.0` | Tagged release |

### Phase 4: Distribution
| # | Step | Done when |
|---|---|---|
| 4.1 | `.deb` package (`cargo-deb`) | Installs on Ubuntu |
| 4.2 | AUR package | Published |
| 4.3 | Flatpak (if feasible) | Published or documented why not |
| 4.4 | Full docs, `CONTRIBUTING.md`, issue templates | Repo looks professional |
| 4.5 | Release `v1.0.0` + post on r/rust, r/linux | Public launch |

---

## 5. Engineering guidelines

### Code
- Idiomatic, safe Rust. **No `unsafe`**: enforced by `unsafe_code = "forbid"` in `[workspace.lints.rust]`. Every crate opts in with `[lints] workspace = true`.
- `cargo fmt` and `cargo clippy --workspace --all-targets -- -D warnings` must pass before every commit. `cargo build` should also be free of cargo manifest warnings.
- No `unwrap()` / `expect()` in library code; use `Result` and `?`. They're OK in tests.
- Public items get `///` doc comments (`#![warn(missing_docs)]` enforces this in `core`).
- Keep `core` free of GTK, X11 and tokio dependencies.
- Add a dependency only in the step that first uses it: the version goes in `[workspace.dependencies]` and `name.workspace = true` goes in the member crate, at the same time.
- Create new crates with `cargo new --vcs none` (the repo already has git).

### Testing
- Unit tests for all `core` logic (grouping, MRU, navigation, slice assignment).
- A mock `WindowBackend` for testing the daemon without a real desktop.
- Manual test checklist per backend before each release.

### Git workflow
- `main` is always buildable.
- One branch per step: `feat/1.2-grouping-mru`, `fix/icon-fallback`, `chore/0.2-workspace`, `ci/0.3-github-actions`.
- Conventional commits: `feat(core): group windows by app`, `fix(x11): handle missing WM_CLASS`, `docs: add demo gif`, `ci: add clippy job`.
- Open a PR into `main` even when working solo (good habit, and it looks good on GitHub). Merge only when CI is green.
- Only `git commit --amend` commits that haven't been pushed.
- Tag releases `v0.1.0`, `v0.2.0`, and so on.

### Performance targets
- Wheel visible less than 50 ms after the shortcut.
- Daemon idle memory under 30 MB.
- No CPU use while idle (event-driven, no polling).

---

## 6. How to work with Claude on this project

- **I'm new to Rust; Wheelie is my first Rust project.**
- **Give complete code for each step**, with simple, plain-language explanations of what each part does and every new Rust concept. (Changed 2026-12-10: previously "let me write the code first, give hints".)
- One small step at a time; wait for me to confirm each step works before moving on.
- Always end a step with: what I learned, the commit message, and the next step.
- Keep explanations simple and concise. Use links to the Rust Book or docs for deeper reading.
- If a decision in section 2 needs to change, say so explicitly and add it to the decision log.

### Starting a new chat
Begin with: *"Current step: X.Y (name). Status: … Problem/goal today: …"*

---

## 7. Progress tracker

- [x] Phase 0: Setup
  - [x] GitHub repo + README
  - [x] 0.1 Rust installed (1.100.1 stable)
  - [x] 0.2 Workspace created (`530151f`)
  - [x] 0.3 CI (GitHub Actions green)
- [x] Phase 1: MVP (X11) — **done (`v0.1.0`)**
  - [x] 1.1 `core` types
  - [x] 1.2 Grouping + MRU (`group_by_app`, `MruList`)
  - [x] 1.3 Slices + navigation (`assign_slices`, `Wheel`)
  - [x] 1.4 `WindowBackend` trait + `MockBackend`
  - [x] 1.5 X11 backend: list + activate
  - [x] 1.6 X11 live window events (`subscribe()`)
  - [x] 1.7 Icon lookup from `.desktop` files
  - [x] 1.8 GTK4 8-slice wheel
  - [x] 1.9 Keyboard handling
  - [x] 1.10 Daemon + Unix socket + `wheelie` CLI
  - [x] 1.11 Wire everything: Alt+Tab → wheel → switch
  - [x] 1.12 Release `v0.1.0` + demo GIF
  - [x] Pre-2.1 polish: friendly app names (`Name=`), GTK pre-warming, optional login autostart
- [ ] Phase 2: More desktops + config
  - [x] 2.1 TOML config (`keys`, `wheel`, `colors`, `animation`) + `wheelie config check`
  - [x] 2.2 Themes (`dark`, `light`, `gta`) + slice outlines + `[colors]` overrides
  - [ ] 2.3 wlroots backend + layer-shell overlay (2.3a daemon refactor + 2.3b wlroots backend done; 2.3c layer-shell + 2.3d docs next)
- [ ] Phase 3: GNOME + polish
- [ ] Phase 4: Distribution

**Current step:** 2.3c Layer-shell overlay (`gtk4-layer-shell` optional feature) + 2.3d Sway/Hyprland docs

---

## 8. Decision log

| Date | Decision | Reason |
|---|---|---|
| 2026-12-08 | Build in Rust | Learn Rust; fast startup; strong CV value |
| 2026-12-08 | Support any Linux desktop via a `WindowBackend` trait | Wider audience; clean architecture |
| 2026-12-09 | Name: Wheelie | Fits the wheel idea; free on crates.io |
| 2026-12-09 | 8 slices + "More…" ring | Readable wheel, GTA-like |
| 2026-12-09 | Keyboard-only, Alt+Tab style controls | Faster than mouse; familiar |
| 2026-12-09 | GTK4 + daemon/CLI split over Unix socket | Instant open; scriptable |
| 2026-12-09 | MVP on X11 (Ubuntu Xorg session) first | Easiest backend to build and test |
| 2026-12-09 | Edition 2024 instead of 2021 (MSRV 1.85) | Current default; new project, nothing to migrate; all planned crates support it |
| 2026-12-09 | Package names prefixed `wheelie-` | A package named `core` would clash with Rust's built-in `core` crate; prefix is also the crates.io convention |
| 2026-12-09 | Repo lives on ext4 (`~/projects/wheelie`), not NTFS | NTFS breaks git file modes, slows cargo builds, and the path had a space |
| 2026-12-09 | Add dependencies only when first used (workspace entry + member entry as a pair) | Cargo's `unused_dependencies` and `unused_workspace_dependencies` lints warn otherwise; manifests stay truthful |
| 2026-12-09 | CI on GitHub Actions with `dtolnay/rust-toolchain` + `Swatinem/rust-cache` | Same checks as local; cached builds; standard Rust setup |
| 2026-12-10 | Claude gives complete code per step with simple explanations (was: hints first) | First Rust project; hints-only was too slow to learn from |
| 2026-12-10 | Step 1.2 split into 1.2a `group_by_app` and 1.2b `MruList` | Smaller steps; grouping and focus tracking are separate concerns |
| 2026-12-11 | `GSK_RENDERER=cairo` for `wheelie-daemon` via launch scripts / autostart | Keeps daemon private RSS ~24–25 MB vs ~170 MB with software GL; `env::set_var` is `unsafe` in edition 2024 |
| 2026-12-11 | `scripts/wheelie-on.sh` and `wheelie-off.sh` manage GNOME `Alt+Tab` binding and autostart | Safe, reversible setup without permanently altering user keybindings |
| 2026-12-12 | Tag-triggered GitHub Actions release workflow (`v*`) | Automated `.tar.gz` + `.sha256` releases starting at `v0.1.0` |
| 2026-12-15 | Pre-warm GTK with one invisible (`opacity(0.0)`) non-focusable wheel closed on idle | `realize()` alone didn't warm fonts/renderer; invisible map cut first-open time from ~47 ms to ~7 ms |
| 2026-12-16 | Keys stored as strings in `core::config`; converted to `gdk::Key` in `ui::KeyMap` | Keeps `wheelie-core` free of GTK while still validating keysym names in `wheelie config check` and daemon startup |
| 2027-01-01 | `[colors]` fields are `Option<Color>` layered on top of a built-in `Theme` (`dark`, `light`, `gta`) | Lets users switch themes with one line while still overriding individual colours cleanly; zero hardcoded colours left in `crates/ui` |
| 2027-01-01 | Daemon uses `Box<dyn WindowBackend + Send>` + `Placement` enum (`X11(Box<X11Backend>)` / `Wayland`) | Backend chosen at runtime (`--backend` / auto-detect); X11-only pointer/placement stays isolated from `WindowBackend` |
| 2027-01-01 | `gtk4-layer-shell` will be an optional Cargo feature (`layer-shell`), built from source in CI/release on `ubuntu-24.04` | Ubuntu 24.04 apt lacks `libgtk4-layer-shell-dev` (only GTK 3's `libgtk-layer-shell-dev` exists); keeps default builds working cleanly on 24.04 |

---

## 9. Known risks

| Risk | Mitigation |
|---|---|
| Wayland blocks global shortcuts and window listing | Per-desktop backends; the desktop's own shortcut runs `wheelie show` |
| GNOME doesn't support layer-shell | Handle GNOME through its own extension in Phase 3 |
| Detecting Alt release reliably | The overlay grabs keyboard focus while open; X11 key grab in the MVP |
| Apps with missing or odd icons | Multi-step icon fallback chain |
| Scope creep | Finish each phase and release before starting the next |