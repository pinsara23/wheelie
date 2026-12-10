# Wheelie: Progress Log

> Updated at the end of every work session. The newest session goes at the top of the session log.
> Plan and decisions live in `WHEELIE_PROJECT_GUIDE.md` (repo copy: `docs/PROJECT_GUIDE.md`). This file records **where we are** and **what we learned**.

---

## 📍 Current position

| | |
|---|---|
| **Phase** | 1: MVP (X11) |
| **Current step** | 1.2 Grouping windows by app + MRU ordering |
| **Status** | Not started. Step 1.1 complete (core types on `feat/1.1-core-types`). |
| **Branch** | `feat/1.1-core-types` (next: `feat/1.2-grouping-mru`) |
| **Last updated** | 2026-12-10 |

### Next actions
1. Push `feat/1.1-core-types`, open the PR, merge when CI is green
2. `git switch main && git pull && git branch -d feat/1.1-core-types`
3. `git switch -c feat/1.2-grouping-mru`
4. Step 1.2: a function that turns a list of `Window`s (MRU order) into `Vec<AppGroup>`, plus unit tests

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

---

## 📓 Session log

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
- **Next:** step 1.1 Install Rust