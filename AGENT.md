# AGENT.md — `idle-theme`

Operating rules and workspace conventions for AI agents and automated tooling working inside `idle-theme`.

## 1. Repository Guardrails

- **Design-system source of truth:** [`ai/AI_UI_CONTRACT.md`](ai/AI_UI_CONTRACT.md) and [`ai/manifest.json`](ai/manifest.json). Run `cargo xtask check` (10/10 gate) before finishing changes that touch crates, styles, exports, `xtask`, or `.run/`.
- **Code quality:** Rust Edition `2024`, Cargo Resolver `3`, `#![forbid(unsafe_code)]`, zero production `.unwrap()`/`.expect()`/`panic!()`, pure `std` inside `xtask/src/sweep_target*.rs` and `xtask/src/release_exe.rs`, UTF-8 (no BOM), LF-only line endings, and strict line caps defined in `.idle-theme-check.toml` (`rs <= 400`, `rs_mod <= 120`, `rs_main <= 120`, `rs_test <= 600`, `css <= 350`).
- **Privacy & COEP:** Zero external font/CSS CDN URLs, zero committed local absolute filesystem paths, and zero OS username leaks.

### 1.1 Google Material Design 3, WCAG 2.2, WAI-ARIA APG & Apple HIG Mandatory Standards

All new and updated components, stylesheets, and TS bridge helpers MUST satisfy these rules (`IT018`–`IT021` default to `warn` in consumer repos for non-breaking upgrades—opt-in `error` via `[rules]`—and are strictly enforced as `error` in `idle-theme`'s `.idle-theme-check.toml`, alongside the crate test suites):

- **Focus Rings (`IT018`, `IT021`):** Never use `outline: none`/`0` on `:focus`/`:focus-visible` (use `outline: 2px solid transparent` so `forced-colors: active` renders system focus outlines). Any interactive-state `box-shadow` rule (`:hover`, `:active`, `.is-active`, `.is-selected`, `.is-checked`, `.is-armed`, `.is-dragging`) must include `:not(:focus-visible)` or preserve `var(--it-focus-ring)`.
- **Non-Text Contrast & Typography (WCAG 1.4.11, 1.4.4):** Interactive control borders must achieve `>= 3.0:1` (`--it-border-strong`), `--it-focus-ring` uses dual-ring contrast (`--it-bg-surface` + `--it-accent-primary`), `--it-text-xs >= 0.75rem`, and text-bearing controls use `min-height` (never fixed `height`).
- **Hit Targets & Motion (WCAG 2.5.8, 2.3.3):** Minimum `24x24px` desktop interactive targets (`44px` under `@media (pointer: coarse)`). `@media (prefers-reduced-motion: reduce)` MUST stay unlayered in `modifiers.css` (keeping `.it-spinner` slowly rotating). Provide `@media (prefers-contrast: more)`, `@media (forced-colors: active)`, and static `color-scheme` declarations.
- **RTL & Logical CSS (`IT019`):** Use CSS logical properties (`padding-inline-*`, `margin-inline-*`, `border-inline-*`, `inset-inline-*`, `text-align: start|end`) instead of physical `left`/`right` properties; mirror directional icons with `.it-icon-rtl-mirror` under `[dir="rtl"]`.
- **Keyboard, Focus & ARIA (`IT020`):** No positive `tabindex`, no `aria-disabled` on roleless `<div>`/`<span>`, and no `onclick` on non-interactive tags without `onkeydown`/`onkeyup` + semantic `role`. Modals/drawers trap & restore focus and close on `Escape`; confirm dialogs use `role="alertdialog"` with safe default focus; radio groups/tabs/menus use roving `tabindex`; hotkey inputs never trap bare `Tab`; slide-to-confirm provides a single-pointer assist fallback (WCAG 2.5.7); tooltips link `aria-describedby` and remain hoverable (`>= 120ms` grace, WCAG 1.4.13); live regions are never nested and banners/error cards default to non-interrupting (`live: false`).

### 1.2 Reuse-First Policy (80–90% Rule, `IT023`)

- **Hunt before creating:** Before creating any new `It*` component or bespoke CSS class, search `ai/manifest.json` for an existing canonical primitive covering **80–90%** of the requirement. Prefer composing or extending an existing primitive via optional slots, variants, or props over introducing a duplicate component.
- **`IT023` (`prefer-canonical-component`):** Flags app-local component class reimplementations and raw HTML/ARIA equivalents lacking canonical `.it-*` classes. Defaults to `warn` in consumer repos, enforced as `error` in `idle-theme`'s `.idle-theme-check.toml`, and supports `[rules]` overrides plus targeted `idle-theme-allow: IT023` comments.
- **Automated parity gates:** Workspace test suites verify exact parity between `ai/manifest.json` and `idle-theme-dioxus` root exports, Studio gallery category coverage (with zero stale `v1`/`v2` duplicates), and TS bridge export uniqueness.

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
