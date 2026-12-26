# AGENT.md — `idle-theme`

Operating rules and workspace conventions for AI agents and automated tooling working inside `idle-theme`.

## 1. Repository Guardrails

- **Design-system source of truth:** [`ai/AI_UI_CONTRACT.md`](ai/AI_UI_CONTRACT.md) and [`ai/manifest.json`](ai/manifest.json). Run `cargo xtask check` (10/10 gate) before finishing changes that touch crates, styles, exports, `xtask`, or `.run/`.
- **Code quality:** Rust Edition `2024`, Cargo Resolver `3`, `#![forbid(unsafe_code)]`, zero production `.unwrap()`/`.expect()`/`panic!()`, pure `std` inside `xtask/src/sweep_target*.rs` and `xtask/src/release_exe.rs`, UTF-8 (no BOM), LF-only line endings, and strict line caps defined in `.idle-theme-check.toml` (`rs <= 400`, `rs_mod <= 120`, `rs_main <= 120`, `rs_test <= 600`, `css <= 350`).
- **Privacy & COEP:** Zero external font/CSS CDN URLs, zero committed local absolute filesystem paths, and zero OS username leaks.

## 2. Workspace Disk Hygiene & Standalone Release Packaging

- **Dev profile (`Cargo.toml`):** `[profile.dev]` uses `debug = "line-tables-only"` and `[profile.dev.package."*"]` uses `debug = 0` to keep active-development `target/debug/` compact.
- **Standalone release staging (`/runnable-executable`):** `/runnable-executable` is listed in `.gitignore` and excluded from `idle-theme-check` (`ignore_globs`) and `repo-hygiene` (`SKIP_DIRS`). Release binaries are staged atomically (`.tmp` copy -> replace -> rename) after verifying `0` loose `.dll` files in `target/release/`.
- **`package-release` (default ~0 GB `target/` wipe):**
  - `cargo xtask package-release` builds `idle-theme-studio` (`--release`), verifies `0` loose `.dll` files, stages `runnable-executable/idle-theme-studio.exe`, and wipes `target/` to ~0 GB (preserving only the running `xtask` executable and skipping/warning on locked files or symlinks/junctions).
  - `--clean-all` is accepted as an explicit alias for the default full wipe.
  - `--keep-debug` cleans `target/release/` (preserving `current_exe` if running from `target/release/`) and runs `sweep-target` (`<= 3 GB / 2d`) to keep a warm `target/debug/` cache.
- **`run-release` CLI launch:** `cargo xtask run-release` launches `runnable-executable/idle-theme-studio.exe` directly without invoking Cargo.
- **`sweep-target` active-dev cap (`<= 3 GB / 2d`):**
  - `cargo xtask sweep-target` prunes `<profile>/build/<crate>/<hash>` (always keeping the single newest hash per crate) and `<profile>/incremental/<session>` older than `2` days or exceeding `3 GiB`.
  - Flags: `--dry-run`, `--max-age-days <N>`, `--max-gb <N>`, and `--all` (recursively wipes everything under `target/` except the running `xtask` executable).
  - Strictly restricted to `<repo_root>/target`; never follows symlinks or Windows NTFS reparse points/junctions.

## 3. IntelliJ IDEA 2026.3 Run Configuration Rules

- Keep `[alias] xtask = "run --package xtask --"` in `.cargo/config.toml` for terminal CLI convenience **only**.
- **NEVER** put a `.cargo/config.toml` alias (e.g. `command="xtask package-release"`) in `.run/*.run.xml`. IntelliJ IDEA 2026.3 rejects non-built-in Cargo subcommands on `RsBuildProfile:*` targets with `Error running '...': Cannot run '...' on 'release'`.
- For every `xtask`-backed `CargoCommandRunConfiguration`:
  - `<option name="buildProfileId" value="dev" />`
  - `<option name="command" value="run --package xtask -- <subcommand>" />` (built-in `run` subcommand; no hardcoded `--release`/`--profile` flags)
  - `<method v="2" />` (no `CARGO.BUILD_TASK_PROVIDER`)
- For `1. Run Studio (Desktop - Release)`, use a direct-launch `ShConfigurationType` (`powershell.exe -NoProfile -ExecutionPolicy Bypass`) that executes `.\runnable-executable\idle-theme-studio.exe` directly — never invoke Cargo, so launching the packaged app never recreates `target/`.
- Keep all `.run/*.run.xml` files UTF-8 (no BOM), LF-only with trailing newline, and valid XML (`&amp;`, `&lt;`, etc.).
