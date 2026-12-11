# Wheelie: Progress Log

> Updated at the end of every work session. The newest session goes at the top of the session log.
> Plan and decisions live in `WHEELIE_PROJECT_GUIDE.md` (repo copy: `docs/PROJECT_GUIDE.md`). This file records **where we are** and **what we learned**.

---

## 📍 Current position

| | |
|---|---|
| **Phase** | 1: MVP (X11) |
| **Current step** | 1.7 Icon lookup from `.desktop` files |
| **Status** | Not started. Step 1.6 complete: live open/close/focus events from X11 keep an `MruList` in real focus order (34 tests passing). |
| **Branch** | `feat/1.6-x11-events` (next: `feat/1.7-icon-lookup`) |
| **Last updated** | 2026-12-11 |

### Next actions
1. Push `feat/1.6-x11-events`, open the PR, merge when CI is green
2. `git switch main && git pull && git branch -d feat/1.6-x11-events`
3. `git switch -c feat/1.7-icon-lookup`
4. Step 1.7: find each app's `.desktop` file (`/usr/share/applications`, `~/.local/share/applications`, `/var/lib/snapd/desktop/applications`, Flatpak exports), match by `StartupWMClass` or file name (case-insensitive), read `Icon=`, resolve it to an icon file path. Must handle `firefox_firefox` (snap), `com.microsoft.VSCode`, `Gnome-terminal`, `Eog`.

### Blockers / open questions
- None

---

## ✅ Completed steps

| Step | Date | Commit / PR | Notes |
|---|---|---|---|
| Repo + README | 2026-12-09 | Initial commit | Repo `pinsara23/wheelie` created |
| 0.1 Install Rust | 2026-12-09 | (no repo changes) | rustc/cargo 1.100.1 stable, rustfmt 1.11.0, clippy 0.1.100; rust-analyzer + Even Better TOML in VS Code; format-on-save enabled |
| 0.2 Workspace | 2026-12-09 | `530151f` `chore: set up cargo workspace with four crates`, merged via PR from `chore/0.2-workspace` | 4 crates, edition 2024, resolver 3, MSRV 1.85, workspace lints, LICENSE-MIT + LICENSE-APACHE, `docs/PROJECT_GUIDE.md` |
| 0.3 CI | 2026-12-10 | `ci: add GitHub Actions workflow for fmt, clippy and test` + `docs: add progress log and update project guide`, PR from `ci/0.3-github-actions` | `.github/workflows/ci.yml` + README badge; first CI run green |
| 1.1 Core types | 2026-12-10 | `feat(core): add Window, AppGroup and Slice types`, PR from `feat/1.1-core-types` | `WindowId` newtype, `Window`, `AppGroup`, `Slice` enum (`App` / `More`), `SLICE_COUNT = 8`; `#![warn(missing_docs)]` in core; template `add()` removed |
| 1.2a Grouping | 2026-12-10 | `feat(core): group windows by app in MRU order` | `crates/core/src/group.rs`: `group_by_app(Vec<Window>) -> Vec<AppGroup>`; 4 tests |
| 1.2b MRU tracker | 2026-12-10 | `feat(core): add MRU list for window focus order`, PR from `feat/1.2-grouping-mru` | `crates/core/src/mru.rs`: `MruList` with `new`, `focus`, `remove`, `ids`, `sort`; 5 tests (9 total in core) |
| 1.3a Slices | 2026-12-11 | `feat(core): assign app groups to wheel slices` | `crates/core/src/slices.rs`: `assign_slices` (≤8 apps → one slice each; 9+ → 7 apps + `More`); 5 tests |
| 1.3b Navigation | 2026-12-11 | `feat(core): add wheel navigation for Tab, Shift+Tab and number keys`, PR from `feat/1.3-slices-navigation` | `crates/core/src/wheel.rs`: `Wheel` with `select_next`, `select_prev`, `select_number`, `selected`; opens on slice 2; 7 tests (21 total in core) |
| 1.4 Backend trait | 2026-12-11 | `feat(backends): add WindowBackend trait and mock backend`, PR from `feat/1.4-backend-trait` | `crates/backends/src/lib.rs`: `WindowBackend` (`name`, `list_windows`, `activate`, `close`) + `BackendError` (thiserror); `mock.rs`: `MockBackend`; 6 tests incl. full pipeline. Deps: `wheelie-core` (path) + `thiserror = "2"` (2.0.21) |
| 1.5 X11 backend | 2026-12-11 | `feat(backends): add X11 backend for listing and focusing windows` + `feat(backends): add x11_list example`, PR from `feat/1.5-x11-backend` | `crates/backends/src/x11.rs`: `X11Backend` (`connect`, EWMH properties, `_NET_ACTIVE_WINDOW` / `_NET_CLOSE_WINDOW` requests); `examples/x11_list.rs`; 3 pure-helper tests (30 total). Dep: `x11rb = "0.14"` (0.14.0). **Tested on the real Xorg session:** lists 4 windows and focusing by ID works |
| 1.6 X11 events | 2026-12-11 | `feat(backends): add live window events with subscribe()` + `feat(backends): add x11_watch example`, PR from `feat/1.6-x11-events` | `WindowEvent` (`Opened` / `Closed` / `Focused`) + `subscribe() -> Receiver<WindowEvent>` in the trait; X11 watcher thread on a second connection listening to root `PropertyNotify`; `MockBackend::with_events`; `diff_clients`; `examples/x11_watch.rs`; 4 new tests (34 total). **Tested live:** focus, open and close all reported and MRU order updated |

---

## 🔍 Findings

Technical discoveries, gotchas and things that worked or didn't. Add to this, don't delete.

| Date | Area | Finding |
|---|---|---|
| 2026-12-09 | Wayland | Ubuntu 24.04 GNOME runs on Wayland by default, which blocks window listing for normal apps. The MVP uses the Xorg session. |
| 2026-12-09 | Dev setup | Keep Rust repos on ext4 (`~/projects/wheelie`), not the NTFS (`ntfs3`) partition: NTFS causes git file-mode noise, slow `target/` writes, and the `New Volume` path has a space. Check with `df -T .`. |
| 2026-12-09 | Rust | `cargo new` now defaults to **edition 2024** (stable since 1.85). Project switched from 2021 to 2024. |
| 2026-12-09 | Cargo | A package named `core` would clash with Rust's built-in `core` crate. Packages are named `wheelie-*`; folders keep short names. In code, `wheelie-core` is `wheelie_core`. |
| 2026-12-09 | Cargo | Rust 1.100's cargo warns on `unused_dependencies` (member crates) **and** `unused_workspace_dependencies` (root `[workspace.dependencies]`). Add a dependency in both places only in the step that first uses it. |
| 2026-12-09 | Cargo | Cargo manifest warnings are not turned into errors by `cargo clippy -- -D warnings`; they only show on build. Check `cargo build` output is warning-free too. |
| 2026-12-09 | Cargo | `cargo new` runs `git init` if the new crate's **parent folder doesn't exist yet** (it did for `crates/core`, created first, but not for the others). Use `cargo new --vcs none` inside the repo. |
| 2026-12-09 | Cargo | A virtual workspace manifest must set `resolver` explicitly (`"3"` for edition 2024). `cargo new` inside a workspace adds the crate to `members` automatically. |
| 2026-12-09 | Licensing | GitHub's "add a license" created a single Apache `LICENSE`. For the Rust-style dual license it was renamed with `git mv LICENSE LICENSE-APACHE` and `LICENSE-MIT` added. |
| 2026-12-10 | Rust | `#![warn(missing_docs)]` at the top of `core/src/lib.rs` + clippy's `-D warnings` in CI = a missing doc comment on any public item fails the build. Kept to `core` only for now. |
| 2026-12-10 | Design | `WindowId` wraps `u64` (X11 IDs are `u32`) to leave room for other backends' handles. `Window.workspace` is `Option<u32>`: `None` = sticky / all workspaces. |
| 2026-12-10 | Design | Core types own their data (`String`, `Vec`), not `&str`, so no lifetimes are needed and values can move freely between backend, core and UI. |
| 2026-12-10 | Design | Grouping keeps order with a `Vec<AppGroup>` plus a `HashMap<String, usize>` (app ID → index). A `HashMap` alone would lose the MRU order. |
| 2026-12-10 | Rust | `match map.get(&k) { Some(&i) => ..., None => map.insert(...) }` compiles: `&i` copies the value out, so the borrow of the map has ended by the time `insert` runs. |
| 2026-12-10 | Rust | `sort_by_key` is a stable sort. `MruList::sort` relies on that: never-focused windows (key `usize::MAX`) keep their original order at the end. |
| 2026-12-10 | Testing | Writing tests first with `todo!()` as the function body compiles, then fails, then goes green: an easy TDD loop. `use super::*` in a test module also brings in the parent's `use` imports. |
| 2026-12-10 | Workflow | Switched to Claude giving complete code per step with simple explanations (first Rust project). Project instructions and guide section 6 updated. |
| 2026-12-11 | Design | With 9+ apps, slices 1–7 are apps and slice 8 is `More` holding all remaining apps in MRU order (`split_off(SLICE_COUNT - 1)`). |
| 2026-12-11 | Design | `Wheel::new` pre-selects slice 2 (index 1), the previous app, like Alt+Tab; with 0 or 1 slices it uses index 0. `selected_index()` returns `None` for an empty wheel. |
| 2026-12-11 | Rust | `usize` can't go below 0 (`0 - 1` panics in debug builds). Wrap backwards with `(i + len - 1) % len`; turn 1-based key numbers into indexes with `checked_sub(1)`. |
| 2026-12-11 | Clippy | Avoid naming a method `next` on a non-iterator type: clippy's `should_implement_trait` lint expects `Iterator`. Used `select_next` / `select_prev`. |
| 2026-12-11 | Design | `WindowBackend` has `name`, `list_windows` (`&self`), `activate` and `close` (`&mut self`). `subscribe()` is deferred to step 1.6 because it needs async. Guide section 3 updated to match. |
| 2026-12-11 | Design | The daemon will hold the backend as `Box<dyn WindowBackend>` (chosen at runtime); generic `<B: WindowBackend>` functions are fine where the type is known at compile time. |
| 2026-12-11 | Cargo | `thiserror = "2"` resolved to 2.0.21. `wheelie-core` added to `[workspace.dependencies]` as `{ path = "crates/core" }`; `cargo build` stayed warning-free, confirming both deps count as used. |
| 2026-12-11 | Testing | `MockBackend` lives in normal (non-test) code so the daemon's tests can use it later. The full-pipeline test (list → group → slices → wheel → activate) is the first test across crates. |
| 2026-12-11 | X11 | `x11rb` 0.14.0 is pure Rust (`RustConnection`), so no system packages are needed and CI is unchanged. Atoms are fetched once with `atom_manager!`, placed in a private `mod atoms` so `missing_docs` doesn't complain about the generated struct. |
| 2026-12-11 | X11 | `_NET_CLIENT_LIST_STACKING` reversed gives "most recently raised first", a good starting order. It is **not** true focus MRU; step 1.6 tracks `_NET_ACTIVE_WINDOW` changes into `MruList`. |
| 2026-12-11 | X11 | Windows are filtered by `_NET_WM_WINDOW_TYPE` (unset, NORMAL or DIALOG) and `_NET_WM_STATE_SKIP_TASKBAR`. On GNOME Xorg this gave exactly the 4 real app windows; no panels or desktop. |
| 2026-12-11 | X11 | Focusing works by sending a `_NET_ACTIVE_WINDOW` client message to the root window with source = 2 (pager/switcher) and `CURRENT_TIME`. Confirmed working on GNOME Xorg (mutter). |
| 2026-12-11 | X11 | Real `WM_CLASS` values: snap Firefox = `firefox_firefox`, VS Code = `com.microsoft.VSCode`, image viewer = `Eog`, terminal = `Gnome-terminal`. Icon lookup (1.7) must match `.desktop` `StartupWMClass`, and case-insensitively. |
| 2026-12-11 | X11 | Firefox showed workspace `all` (`_NET_WM_DESKTOP = 0xFFFFFFFF`): likely on a second monitor (GNOME puts secondary-monitor windows on all workspaces) or "Always on Visible Workspace". Handled as `workspace: None`. |
| 2026-12-11 | X11 | X11 window IDs are printed in decimal by the example (e.g. `56623111`); `activate` checks the ID is still in the client list and returns `WindowNotFound` otherwise (verified with a fake ID). |
| 2026-12-11 | Design | **Changed from the guide:** live events use a std `thread` + `std::sync::mpsc` channel, not an async stream. `subscribe()` is now in the trait and returns `Receiver<WindowEvent>`. tokio arrives at step 1.10 and can bridge from this channel. |
| 2026-12-11 | X11 | The watcher uses its **own** X connection (blocking `wait_for_event` would otherwise stall listing/focusing) and selects `PROPERTY_CHANGE` on the root window. It reacts to `_NET_CLIENT_LIST_STACKING` (diff → opened/closed) and `_NET_ACTIVE_WINDOW` (→ focused). Focus `0` (desktop) is ignored. |
| 2026-12-11 | X11 | Live test on GNOME Xorg: focus changes, a new VS Code window opening and closing were all reported correctly. A new window appears at the **end** of the MRU list until it is focused (expected: `MruList::sort` puts unknown IDs last). |
| 2026-12-11 | X11 | The watcher thread only notices the receiver is gone on its next event (it is blocked in `wait_for_event`). Fine for now; the daemon will keep the receiver alive for its whole life. |
| 2026-12-11 | Testing | `MockBackend::with_events` + `subscribe()` replays fixed events through a real channel; the channel closes when `subscribe` returns (sender dropped), so `rx.iter().collect()` finishes. |

---

## 🦀 Rust concepts learned

| Concept | Learned in step | My notes / where to read more |
|---|---|---|
| rustup, toolchains, components | 0.1 | rustup manages toolchains (`stable`); rustfmt, clippy, rust-analyzer are components. https://rust-lang.github.io/rustup/ |
| cargo basics | 0.1 | `cargo new`, `build`, `run`, `test`, `fmt`, `clippy`. https://doc.rust-lang.org/cargo/ |
| Macros (`println!`) | 0.1 / 0.2 | The `!` marks a macro; macros can take a variable number of arguments. Book ch. 19.5 |
| Crate vs package | 0.2 | Crate = one compilation unit; package = folder with `Cargo.toml`, max 1 lib + any number of bins. Book ch. 7.1 |
| Library vs binary crate | 0.2 | `src/lib.rs` (importable) vs `src/main.rs` (executable). `[[bin]]` renames a binary (`wheelie-ui` → `wheelie`). |
| Workspaces | 0.2 | Virtual manifest, shared `Cargo.lock` + `target/`, `[workspace.package]` inherited with `field.workspace = true`. Book ch. 14.3 |
| Workspace dependencies | 0.2 | Versions in `[workspace.dependencies]`, members use `name.workspace = true`. |
| Lints (`[workspace.lints]`) | 0.2 | `unsafe_code = "forbid"`; crates opt in with `[lints] workspace = true` (not inherited automatically). |
| Editions | 0.2 | Opt-in language changes per crate; crates of different editions still link together. |
| Unit tests (`#[cfg(test)]`, `#[test]`) | 0.2 | Template `it_works` test in each `lib.rs`; run with `cargo test`. Book ch. 11 |
| Dual licensing (SPDX `MIT OR Apache-2.0`) | 0.2 | Users pick either; Apache adds a patent grant. Rust ecosystem convention. |
| CI with GitHub Actions | 0.3 | Workflow YAML → jobs on fresh VMs → steps (`run:` / `uses:`). Same fmt/clippy/test commands as local. |
| Structs (named fields, `pub` fields) | 1.1 | Fields are private by default even on a `pub struct`. Book ch. 5 |
| Newtype pattern (tuple struct) | 1.1 | `struct WindowId(pub u64)`: type safety at zero runtime cost. Book ch. 20.3 |
| `#[derive]` traits | 1.1 | `Debug`, `Clone`, `Copy`, `PartialEq`/`Eq`, `Hash`. `Copy` only for types without heap data (no `String`/`Vec`). Book appendix C |
| Enums with data | 1.1 | `Slice::App(AppGroup)` / `Slice::More(Vec<AppGroup>)`; handled with `match` later. Book ch. 6 |
| `Option<T>` | 1.1 | `Some(x)` / `None` instead of null. Book ch. 6.1 |
| Ownership: `String` vs `&str` | 1.1 | Owned fields avoid lifetimes; moving a struct moves its data. Book ch. 4 |
| `const`, `usize` | 1.1 | Compile-time constants; `usize` is the type for lengths/indexes. Book ch. 3.1 |
| Doc comments + crate attributes | 1.1 | `//!` crate docs, `///` item docs, `#![...]` applies to the whole crate. View with `cargo doc --open`. |
| Modules (`mod`, `pub use`) | 1.2a | `pub mod group;` loads `group.rs`; `pub use` re-exports so users write `wheelie_core::group_by_app`. Book ch. 7 |
| `let mut` | 1.2a | Variables are immutable unless marked `mut`. Book ch. 3.1 |
| `Vec`, `HashMap` | 1.2a | Growable list; key → value map. Book ch. 8 |
| Moving, borrowing, cloning | 1.2a | `for x in vec` moves items out; `&x` borrows to look; `.clone()` copies when you need a value twice. Book ch. 4 |
| `match` | 1.2a | Like `switch`, but every case must be handled. Book ch. 6.2 |
| Implicit return | 1.2a | The last expression without `;` is the function's return value. Book ch. 3.3 |
| Iterators + closures | 1.2a | `.iter().map(\|w\| ...).collect()`; `\|args\| body` is an inline function. Book ch. 13 |
| `todo!()` + TDD | 1.2a | Placeholder that compiles and panics when run; write tests first. |
| `impl` blocks, methods | 1.2b | Methods live in `impl Type { ... }`; `Self` = the type. Book ch. 5.3 |
| `&self` vs `&mut self` | 1.2b | Read-only vs mutating methods, checked at compile time. Book ch. 5.3 |
| Private fields (encapsulation) | 1.2b | `order` has no `pub`, so callers must use `focus` / `remove`, which keep the list free of duplicates. |
| `Default` | 1.2b | `#[derive(Default)]` + `Self::default()` gives an empty value; satisfies clippy's `new_without_default`. |
| Slices (`&[T]`, `&mut [T]`) | 1.2b | A borrowed view into a `Vec`; cheap to return, no copying. Book ch. 4.3 |
| `retain`, `position`, `sort_by_key`, `unwrap_or` | 1.2b | Keep matching items; find an index; stable sort by key; fallback value for `None`. |
| `into_iter()` vs `iter()` | 1.3a | `into_iter()` consumes the collection and yields owned items; `iter()` only borrows them. Book ch. 13.2 |
| Enum variants as functions | 1.3a | `.map(Slice::App)` = `.map(\|g\| Slice::App(g))`. |
| `split_off`, early `return`, `mut` parameters | 1.3a | Cut a `Vec` in two; leave a function early; let a function change a value it owns. |
| Ranges, `matches!` | 1.3a | `1..=n` includes `n`, `1..n` doesn't; `matches!(x, Pattern)` → `bool`, `_` = anything. |
| Modular arithmetic (`%`) | 1.3b | `(i + 1) % len` wraps forward; `(i + len - 1) % len` wraps backward without going below 0. |
| `if` as an expression | 1.3b | `let x = if cond { 1 } else { 0 };` Book ch. 3.5 |
| `Vec::get` | 1.3b | Returns `Option<&T>` instead of panicking like `v[i]` on a bad index. |
| `checked_sub`, match guards | 1.3b | `checked_sub` returns `None` on underflow; `Some(i) if i < len =>` adds a condition to a match arm. Book ch. 19.2 |
| Traits | 1.4 | `trait X { fn ...; }` = a contract; `impl X for Type` fills it in; missing methods won't compile. Book ch. 10.2 |
| `Result<T, E>` | 1.4 | `Ok(value)` / `Err(error)`; no exceptions. Book ch. 9.2 |
| `?` operator | 1.4 | Returns the error early, otherwise unwraps the `Ok` value. Tests can return `Result<(), E>` to use it. Book ch. 9.2 |
| `thiserror` | 1.4 | `#[derive(thiserror::Error)]` + `#[error("...")]` writes the `Display` message for an error enum. https://docs.rs/thiserror |
| `&'static str`, lifetimes | 1.4 | Text that lives for the whole program (string literals). Book ch. 10.3 |
| Generics with trait bounds | 1.4 | `fn f<B: WindowBackend>(b: &B)`: one copy per concrete type, chosen at compile time. Book ch. 10.1 |
| Trait objects, `Box<dyn Trait>` | 1.4 | Type chosen at runtime; `Box` puts it on the heap because its size isn't known at compile time. Book ch. 18.2 |
| `any`, `unwrap_err` | 1.4 | `any` = at least one item matches; `unwrap_err` gets the error out (tests only). |
| Path dependencies | 1.4 | `{ path = "crates/core" }` uses a local crate instead of crates.io. |
| `map_err` + `impl Trait` arguments | 1.5 | `map_err(conn_err)` converts a library's error into ours so `?` works; `fn f(e: impl Display)` accepts any displayable type. Book ch. 9.2, 10.2 |
| `From` / `TryFrom` | 1.5 | `u64::from(u32)` can't fail; `u32::try_from(u64)` returns a `Result` because it can. https://doc.rust-lang.org/std/convert/ |
| Importing a trait for its methods (`as _`) | 1.5 | `use ...::ConnectionExt as _;` adds methods like `get_property` without importing the name. |
| `ok_or_else`, `copied`, `filter` on `Option` | 1.5 | Turn `None` into an error; copy a `&u32` into a `u32`; keep `Some` only if a condition holds. |
| Byte strings, `from_utf8_lossy` | 1.5 | `b"text"` is `&[u8]`; `String::from_utf8_lossy` turns bytes into text without crashing. |
| Cargo examples, `main` returning `Result` | 1.5 | `examples/x.rs` run with `cargo run --example x`; `fn main() -> Result<(), Box<dyn Error>>` lets `?` work in `main`. |
| `if let`, `enumerate`, format alignment | 1.5 | `if let Some(x) = ...` handles one case; `.enumerate()` gives `(index, item)`; `{:>10}` / `{:<24}` align columns. |
| External macros (`atom_manager!`) | 1.5 | Crates can provide macros that generate code (here, a struct of X11 atoms). |
| Threads (`thread::spawn`, `move` closures) | 1.6 | Runs code at the same time; `move` hands ownership of captured values to the new thread. Book ch. 16.1 |
| Channels (`std::sync::mpsc`) | 1.6 | `let (tx, rx) = mpsc::channel();` — `tx.send(x)` on one thread, `rx.recv()` / `for x in rx` on another; ends when all senders are dropped. Book ch. 16.2 |
| Taking `self` by value | 1.6 | `fn watch(self, ...)` consumes the struct, so the thread owns the watcher connection. |
| `let ... else` | 1.6 | `let Ok(x) = f() else { return };` binds on match, otherwise the `else` block must leave (`return` / `continue`). |
| Builder-style methods | 1.6 | `fn with_events(mut self, ...) -> Self` lets you chain `MockBackend::new(..).with_events(..)`. |
| `let _ =`, `chain`, `join` | 1.6 | Deliberately ignore a result; join two iterators end to end; glue strings with a separator. |

---

## 🐛 Problems & fixes

| Date | Problem | Cause | Fix |
|---|---|---|---|
| 2026-12-09 | VS Code `settings.json` invalid after adding `[rust]` block | Missing comma after the `github.copilot.enable` object | Added `,` between the two entries |
| 2026-12-09 | Repo on `/media/pinsara/New Volume` | Partition is NTFS (`ntfs3`) | Fresh `git clone` into `~/projects/wheelie` (ext4); removed the old copy |
| 2026-12-09 | `warning: unused dependency` in `backends`, `daemon`, `ui` | Internal deps listed but no code uses them yet | Emptied those `[dependencies]` sections; deps come back at 1.4 / 1.8 / 1.10 |
| 2026-12-09 | `warning: unused workspace dependency` in root `Cargo.toml` | Same lint for `[workspace.dependencies]` | Emptied `[workspace.dependencies]` (comment placeholder only) |
| 2026-12-09 | `git add .` failed: `'crates/core/' does not have a commit checked out` | `cargo new` created a nested `.git` in `crates/core` | `rm -rf crates/core/.git crates/core/.gitignore` |
| 2026-12-09 | `LICENSE-MIT` missing from the 0.2 commit | File was never saved in the editor | Created it with `cat > LICENSE-MIT <<'EOF' ... EOF`, then `git commit --amend --no-edit` (safe because not yet pushed) |
| 2026-12-10 | Hints-only teaching was too hard as a first Rust project | No Rust background yet | Switched to complete code per step with simple explanations |
| 2026-12-11 | `x11_list -- 1234` and `-- 1` returned `Error: WindowNotFound(...)` | Placeholder IDs, not real window IDs | Used a real ID from the list (`56623111`, Eog); the window came to the front |

---

## 📓 Session log

### 2026-12-11: Step 1.6 live window events
- Decided on std threads + `mpsc` channels for events (tokio later at 1.10)
- Added `WindowEvent` and `subscribe()` to the `WindowBackend` trait
- `MockBackend`: `events` field, `with_events` builder, `subscribe` replays them; 2 new tests (events in order; events keep `MruList` correct)
- `X11Backend`: `active_window`, `watch` (runs on its own thread with a second connection), `subscribe`, `diff_clients`; 2 new tests
- New `examples/x11_watch.rs`: live event log with the MRU order after each event
- **Live test passed:** focus switching reorders MRU; opening and closing a VS Code window reported `opened` / `closed`
- 34 tests passing (21 core + 13 backends); fmt and clippy clean
- **Next:** step 1.7 icon lookup

### 2026-12-11: Step 1.5 X11 backend
- Checked the session is Xorg (`$XDG_SESSION_TYPE` = `x11`)
- Added `x11rb = "0.14"` (0.14.0) to the root and to `wheelie-backends`
- New `crates/backends/src/x11.rs`: `X11Backend::connect`, window listing from `_NET_CLIENT_LIST_STACKING` with type/skip-taskbar filtering, `WM_CLASS` → app ID, `_NET_WM_NAME` / `WM_NAME` → title, `_NET_WM_DESKTOP` → workspace; `activate` / `close` via EWMH client messages; 3 tests for the pure helpers
- New `examples/x11_list.rs`: prints windows, a wheel preview, and focuses a window by ID
- **Real desktop test passed:** 4 windows listed (VS Code, Firefox, Eog, Terminal), correct wheel preview, focusing Eog by ID worked
- 30 tests passing (21 core + 9 backends); fmt and clippy clean
- **Next:** step 1.6 live window events

### 2026-12-11: Step 1.4 backend trait
- Added the first real dependencies: `wheelie-core` (path) and `thiserror` (2.0.21) in the root and in `wheelie-backends`
- Replaced the template in `crates/backends/src/lib.rs` with the `WindowBackend` trait and `BackendError`
- New `mock.rs` with `MockBackend`; 6 tests, including generics vs `Box<dyn>` and a full list → group → slices → wheel → activate pipeline
- 27 tests passing (21 core + 6 backends); build warning-free; fmt and clippy clean
- **Next:** step 1.5 X11 backend

### 2026-12-11: Step 1.3 slices + navigation
- Split step 1.3 into **1.3a** and **1.3b**
- **1.3a:** new module `slices.rs` with `assign_slices` (8 apps max; 9+ → 7 apps + `More`); 5 tests covering 0, 1, 8, 9 and 12 apps
- **1.3b:** new module `wheel.rs` with `Wheel` (`select_next`, `select_prev`, `select_number`, `selected`), opens on the previous app; 7 tests
- 21 tests passing; fmt and clippy clean
- **Next:** step 1.4 `WindowBackend` trait

### 2026-12-10: Step 1.2 grouping + MRU
- Switched the workflow: Claude now gives complete code with simple explanations (project instructions + guide section 6 updated)
- Split step 1.2 into **1.2a** and **1.2b**
- **1.2a:** new module `group.rs` with `group_by_app` (a `Vec` + `HashMap` index keeps MRU order); 4 tests written first with `todo!()`
- **1.2b:** new module `mru.rs` with `MruList` (`focus`, `remove`, `ids`, `sort`); 5 tests
- 9 tests passing; fmt and clippy clean
- **Next:** step 1.3 slice assignment + navigation

### 2026-12-10: Step 1.1 core types
- Branched `feat/1.1-core-types` from `main`
- Replaced the template in `crates/core/src/lib.rs` with `SLICE_COUNT`, `WindowId`, `Window`, `AppGroup` and `Slice`, all documented; added `#![warn(missing_docs)]`
- fmt, clippy (`-D warnings`), build and test all clean (core now has 0 tests; real tests start in 1.2)
- **Next:** step 1.2 grouping + MRU ordering

### 2026-12-09 → 12-10: Phase 0 setup
- **0.1:** Rust 1.100.1 already installed; added rust-analyzer component, VS Code extensions and format-on-save; verified with a throwaway `hello-rust` project
- Moved the repo from NTFS to `~/projects/wheelie` (ext4)
- **0.2:** created the workspace (edition 2024, resolver 3, MSRV 1.85, `unsafe_code = "forbid"`), crates `wheelie-core`, `wheelie-backends`, `wheelie-daemon`, `wheelie-ui` (+ `wheelie` bin); fixed cargo's unused-dependency warnings; removed a nested `.git`; dual license; committed `530151f` and merged the PR
- **0.3:** added `.github/workflows/ci.yml` (fmt, clippy, test) and the README CI badge; first CI run green. **Phase 0 complete.**
- Updated the guide: edition 2024, `wheelie-` package names, ext4 location, add-dependencies-when-used rule
- **Next:** step 1.1 `core` types

### 2026-12-09: Planning
- Finalised the idea, name (Wheelie), controls, architecture and roadmap
- Created the GitHub repo and README; set up the Claude project
- **Next:** step 0.1 Install Rust