# 003 — Cross-App Migration Plan (Phase 4)

- **Phase:** Phase 4A -> 4B — Cross-App Migration Planning & Wave-Gated Rollout
- **Status:** Ready for Peer Review — Plan Only (zero edits executed in consuming repos or `idle-theme` crates)
- **Baseline Release:** `https://github.com/IdleThought/idle-theme.git` (tag `v0.1.2`)
- **Locked Toolchain:** Rust Edition `2024` | Cargo Resolver `3` | MSRV `1.95` | `#![forbid(unsafe_code)]` | zero Node.js/npm inside `idle-theme` | zero external font/CSS CDNs (`COEP: require-corp` safe) | UTF-8 (no BOM) | LF-only (`\n`)
- **Rollout Order:** `1. idle-sim-craft` (Pilot #1) -> `2. idle-sync` (Pilot #2) -> `3. idle-resource` (App #3) -> `4. idle-market` (App #4)
- **Companion Docs:** [001-architecture.md](../spec/001-architecture.md) · [002-tokens-density-guidelines.md](../spec/002-tokens-density-guidelines.md) · [003-component-icon-catalog.md](../spec/003-component-icon-catalog.md) · [001-core-and-guardrails-plan.md](./001-core-and-guardrails-plan.md) · [002-studio-ui-plan.md](./002-studio-ui-plan.md) · [AI_UI_CONTRACT.md](../../ai/AI_UI_CONTRACT.md)

---

## 1. Standard 2-Stage Migration Playbook & AI Guardrail Onboarding

### 1.1 Rollout Order & Wave-Gating Philosophy

Each consuming application migrates sequentially behind explicit build, lint, runtime, and visual gates so every architectural edge case is proven once on the smallest blast radius before advancing to the next app:

1. **Pilot #1 — `idle-sim-craft` (`v1.0.0`, Dioxus `0.7.10` Desktop + Axum `0.8.9` LiveView + Docker):** Only 2 legacy static themes (`dark`/`light`), zero custom theme JSON files to migrate, and the highest infrastructure stress test (MSRV `1.88` -> `1.95`, `Dockerfile` HTTPS git fetch, headless server purity, `COEP: require-corp`, anti-flash boot color, 21 NIKKE domain variables, and 23 emoji/Unicode icon replacements).
2. **Pilot #2 — `idle-sync` (`v0.1.0`, Tauri `2.13.1` + Vanilla TS `5.9.3` / Vite `6.4.6`):** Stress-tests the non-Dioxus zero-Node `ts/` bridge across two Vite HTML entries (`index.html` and `toast.html`), multi-webview layout coupling (`--is-*`), Trusted-Types-safe `createItIcon(...)` DOM generation, and `lime-spark` swatch backward compatibility.
3. **App #3 — `idle-resource` (`v0.1.0` / `v1.4.2` baseline, Dioxus `0.7.10` Desktop + pure-Rust Win32 tray/taskbar):** Stress-tests `idle-theme-core` minimal runtime purity inside `--tray-only` (`<= 18 MiB` RAM cap), live `VibeTweaks` propagation into Win32 GDI/SDF renderers, 10-theme hex-drift resolution, 8-swatch legacy migration, and zero-Node/zero-Docker `xtask` integration.
4. **App #4 — `idle-market` (`v4.3.0`, Dioxus `0.7.10` Desktop + dual-profile KIT compliance):** Highest compliance and hygiene coupling (`19` -> `24` `[workspace.dependencies]` invariant, `99_COVERAGE_MANIFEST.md` `100%` `git ls-files` parity, `Liquid` glass no-nested-blur rule, dual-profile `Standard` / `KIT (31d)` distinct-theme enforcement, and `Plain English` / `Zero-Knob` preservation). Unblocked by `idle-theme` `v0.1.1` dual-profile lockout/callback enhancements and `builtin` serde alias compatibility (§7.1).

### 1.2 Stage 1 (`compat`) Contract — Repeatable Per-App Checklist

Every app enters migration via a low-risk, shippable Stage 1 (`compat`) wave that establishes the shared contract without breaking legacy styles mid-flight:

1. **Add Tagged Public HTTPS Git Dependencies (`Cargo.toml`):**
   Pin every required `idle-theme` crate under `[workspace.dependencies]` to the exact release tag (omitting `idle-theme-dioxus` in `idle-sync`):

   ```toml
   [workspace.dependencies]
   idle-theme-core   = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.2" }
   idle-theme-css    = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.2" }
   idle-theme-icons  = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.2" }
   idle-theme-dioxus = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.2" } # omit in idle-sync
   idle-theme-check  = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.2", default-features = false }
   ```

2. **Optional Local Pre-Release Iteration (`.cargo/config.local.toml`, Gitignored):**
   During active design-system development only, place a local override in a gitignored `.cargo/config.local.toml` (never in committed `.cargo/config.toml` — rule `IT011` rejects committed local `[patch]` entries pointing at `idle-theme.git`):

   ```toml
   [patch."https://github.com/IdleThought/idle-theme.git"]
   idle-theme-core   = { path = "../idle-theme/crates/idle-theme-core" }
   idle-theme-css    = { path = "../idle-theme/crates/idle-theme-css" }
   idle-theme-icons  = { path = "../idle-theme/crates/idle-theme-icons" }
   idle-theme-dioxus = { path = "../idle-theme/crates/idle-theme-dioxus" }
   idle-theme-check  = { path = "../idle-theme/crates/idle-theme-check" }
   ```

   Invoke Cargo with `cargo --config .cargo/config.local.toml ...`, and always re-verify without `--config` before closing a wave.

3. **Add Repo-Local `.idle-theme-check.toml` (`schema_version = 1`, `legacy_stage = "compat"`):**
   - `legacy_stage = "compat"` downgrades `IT009` (`no-legacy-unprefixed-vars`) to a warning while keeping `IT001` (raw colors outside allowlisted files), `IT003` (raw inline `<svg>` outside allowlists or `data-it-chart="true"`), `IT007` (unapproved `--it-*` / `.it-*` symbols), `IT008` (no nested `backdrop-filter`), `IT010` (COEP external URLs and local path leaks), and `IT011` (UTF-8 no BOM, LF-only, committed `[patch]`, safety) as hard errors from Day 1.
   - Temporary Stage 1 `[rules]` overrides (`IT002`, `IT004`, `IT005`, `IT006`, `IT012` set to `"warn"`) are permitted strictly for pre-existing legacy debt that is eliminated in Stage 2. Never suppress `IT007`, `IT008`, `IT010`, or `IT011`.
   - Declare exact per-app domain allowlists (`allow_vars`, `allow_var_prefixes`, `allow_domain_files`, `allow_color_files`, `allow_svg_files`, `allow_external_url_files`, `allow_unsafe_files`) matching `ai/AI_UI_CONTRACT.md`.

4. **Wire `idle-theme-check` into `cargo xtask` / CI Gate:**
   - Call `idle_theme_check::{LintConfig, run_lint}` in-process inside the app's `xtask` (`default-features = false` avoids pulling `clap` into `xtask`), failing with a non-zero exit status on `report.has_errors()`.
   - Where `xtask` does not yet exist (`idle-sync`), add a lightweight `xtask` crate + `.cargo/config.toml` `[alias]`. In `idle-market`, wire `idle-theme-check` into a dedicated `cargo test` integration guard (`crates/idle-market-core/tests/theme_guardrails.rs`) or an `#![forbid(unsafe_code)]` `xtask` crate (§6.2).

5. **Sync/Vendor `ai/` Contract & Onboard AI Agent Instructions:**
   - Copy `ai/AI_UI_CONTRACT.md` and `ai/manifest.json` verbatim from the pinned `idle-theme` tag into each consuming repo's `ai/` directory (or verify SHA-256 parity in `xtask` via `idle_theme_check::export_contract(Path::new("ai"), true)`).
   - Add the concise mandatory guardrail block below to each repo's `AGENT.md` / `AGENTS.md` (and `.github/copilot-instructions.md` if adopted later). Keep it compact so `idle-sim-craft`'s `AGENTS.md <= 120`-line ceiling stays comfortable:

   ```markdown
   ### `idle-theme` UI Guardrail & Stop-and-Propose Protocol
   - Read `ai/AI_UI_CONTRACT.md` (and query `ai/manifest.json`) before any UI/CSS/icon edit.
   - Never introduce raw `#hex`/`rgb()`/`hsl()`/`oklch()` colors, raw `px`/`rem` spacing/radii/z-index, bespoke UI `.css` classes, inline UI `<svg>` icons, emoji/Unicode UI icons, or native HTML `title=` tooltips.
   - Only consume canonical `--it-*` vars, `.it-*` classes, `It*` primitives, `IconId` (or TS `createItIcon`), and this repo's allowlisted domain namespace in `.idle-theme-check.toml`.
   - If a needed component, variant, token, or icon is missing from `ai/manifest.json`, STOP and emit `[IDLE-THEME PROPOSAL]` (app & screen, gap type, requested name, closest existing primitive, cross-app vs domain scope, proposed spec, workaround blocked) before writing any workaround.
   ```

6. **Mount Provider / Bridge & Appearance Settings Panel:**
   - Dioxus apps: wrap root UI in `ItThemeProvider` with `legacy_aliases: true` during Stage 1, pass `AppThemeDefaults` (`IDLE_SIM_CRAFT_DEFAULTS`, `IDLE_RESOURCE_DEFAULTS`, or `IDLE_MARKET_DEFAULTS`), `SeriesNamespace`, and `os_prefers_dark`.
   - Tauri/TS (`idle-sync`): generate and commit the 6-file bridge via `export-ts --legacy-aliases`, call `applyThemeBundle(...)` on boot and `"theme:updated"` IPC events.
   - Mount `ItAppearanceSettingsPanel` (or its 9-section schema-aligned TS view in `idle-sync`) backed by atomic local config + `themes/<id>.json` persistence.

### 1.3 Stage 2 (`strict`) Contract — Cutover & Hardening

1. Replace all remaining legacy unprefixed CSS variables (`--bg-*`, `--border-*`, `--text-*`, `--accent-*`, `--status-*`, `--space-*`, `--radius-*`, `--shadow-*`, `--glass-*`, `--font-*`, `--ease-*`, `--z-*`, `--card-*`, `--page-*`, `--table-*`, `--ambient-glow-*`, `--chart-*`, `--scrollbar-*`) with canonical `--it-*` tokens.
2. Replace all raw inline UI `<svg>` icons, emoji/Unicode icons, native `title=`/`title:`/`.title =` tooltips, and raw unstyled `<button>` elements with `ItIcon`/`IconId` (or TS `createItIcon`), `ItInfoTip`/`aria-label`, and canonical `.it-*` button classes. Mark data-visualization SVGs explicitly with `data-it-chart="true"`.
3. Remove `LEGACY_ALIAS_CSS`: set `legacy_aliases: false` on `ItThemeProvider` (and drop any `legacy-aliases` feature flag), or re-run `export-ts` without `--legacy-aliases` in `idle-sync`.
4. Delete all temporary Stage 1 `[rules]` warning overrides and temporary file allowlists from `.idle-theme-check.toml`, and flip `legacy_stage = "strict"`.
5. Confirm `idle-theme-check check` (via `cargo xtask`) exits `0` with **`0 errors, 0 warnings`**, alongside the app's native clippy, test, soak, and packaging gates.

### 1.4 Upstream Feedback Loop ("Fix Once, Update Everywhere")

Whenever migrating or maintaining any consuming app exposes a missing component, variant, token, icon, or visual bug:

1. **File `[IDLE-THEME PROPOSAL]`:** Stop in the consuming app (do not patch around it locally). Record the consuming app/screen, gap type (`Component | Variant | Token | Icon | Domain Namespace Extension`), requested name, closest existing primitive, scope assessment (shared across 2+ apps vs single-app domain), proposed spec (states, Comfortable/Compact sizing, ARIA/keyboard, WCAG 2.1 notes), and explicit confirmation request.
2. **Implement & Visually Verify in `idle-theme`:** Build the fix/addition in `idle-theme`, regenerate deterministic artifacts (`cargo xtask export-contract && cargo xtask export-ts --out ts`), inspect visually across dark/light themes, density modes, and glass tiers in `idle-theme-studio`, and pass `cargo xtask check` (`0` lint/WCAG/determinism/purity/hygiene issues).
3. **Bump & Tag `v0.1.x`:** Run `cargo xtask bump 0.1.x`, regenerate `ai/` + `ts/`, verify `cargo xtask release-prep --dry-run`, commit, create annotated tag `v0.1.x`, and push `origin main --tags` manually.
4. **Propagate to Consumers:** Bump `tag = "v0.1.x"` in consuming repos' `Cargo.toml`, resync vendored `ai/` (and `ts/` in `idle-sync`), and re-run each app's `cargo xtask` / test / build verification gates.

---

## 2. Live Pre-Migration Baseline & Prerequisite Checkpoints

Read-only inspection of all four target repositories on `2026-12-25` established the exact starting baseline below:

| App | Branch & Working Tree | HEAD Commit & Version | Edition / MSRV | UI Stack | Existing `xtask` / Hygiene Gates | Agent Doc | Largest Files (Live LOC) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`idle-sim-craft`** | `main...origin/main` (**clean**) | `c975606` (`v1.0.0`) | `2024` / **`1.88`** | Dioxus `0.7.10` Desktop + Axum `0.8.9` LiveView | `xtask`: `calibrate-meta`, `check-docs`, `check-wasm`, `build-cuda`, `run-cuda`; `Dockerfile` (`rust:1.88-bookworm`) | `AGENTS.md` (37/120 lines) + `.agents/agents/context-curator.md` | CSS: `components.css` (`2,575`), `tokens.css` (`154`); RS: `optimizer.rs` (`13,246`), `engine.rs` (`13,240`), `rule_parser.rs` (`6,215`) |
| **`idle-sync`** | `main...origin/main` (**clean**) | `4625adc` (`v0.1.0`) | `2024` / `1.95` | Tauri `2.13.1` + Vanilla TS `5.9.3` / Vite `6.4.6` | None (`npm run typecheck && npm run build && npm test` in `apps/idle-sync-desktop/ui`) | `AGENT.md` (93 lines) | CSS: `layout.css` (`345`), `chrome.css` (`337`), `controls.css` (`333`); TS: `settings_toasts.ts` (`296`), `dom.ts` (`289`), `main.ts` (`284`); JS: `youtube_bridge.js` (`296`), `youtube_browse_bridge.js` (`211`); Test RS: `youtube_browse_tests.rs` (`445`) |
| **`idle-resource`** | `main...origin/main` (**clean**) | `e1d54e1` (`v0.1.0`, `v1.4.2` committed) | `2024` / `1.95` | Dioxus `0.7.10` Desktop + pure-Rust Win32 tray/taskbar | `xtask`: `check-docs` (11 gates incl. zero-hex, Single-Tooltip, zero-Node/Docker ban, caps `350`/`150`/`120`/`400`/`600`) + `soak` | `AGENTS.md` (96 lines) | CSS: `process_table.css` (`324`), `charts.css` (`284`), `theme_studio.css` (`280`); Test RS: `bottleneck_tests.rs` (`588`), `net_health_tests.rs` (`506`), `config_tests.rs` (`448`) |
| **`idle-market`** | `main...origin/main` (**clean**) | `4eaf5c6` (`v4.3.0`) | `2024` / `1.95` | Dioxus `0.7.10` Desktop + `tray-icon` daemon | No `xtask`; `architecture_hygiene.rs` (`900`/`1000`/`250` LOC + clippy ratchets), `utf8_hygiene.rs`, `static_hygiene.rs` (`dep_count == 19`, `forbid_unsafe_count == 7`, nested blur, `99_COVERAGE_MANIFEST.md` parity), `INV-91` (`dep_count == 19`) | `AGENT.md` (141 lines) | CSS: `components.css` (`7,169`), `tokens.css` (`256`); Test RS: `scheduler.rs` (`992`), `batch2_p1_9_to_p1_12.rs` (`984`), `v31_v320_walker.rs` (`976`) |

> **Baseline Reconciliation Notes (vs earlier Phase 0 notes):**
> - **`idle-resource`:** Prior `v1-4-1-target-app-bottleneck-ux` work (`9e8d58f`) and follow-on `v1.4.2` (`e1d54e1`) are already committed on `main`; the working tree is clean.
> - **`idle-market`:** Prior Phase 4.5 AI Research suite work (`4eaf5c6`) is already committed on `main` and workspace version is now `4.3.0` (up from `4.2.0` in the Phase 0 audit). `[workspace.dependencies]` count remains exactly **`19`**.
> - **Standing Prerequisite Checkpoint Rule:** Before starting any migration wave in any repo, re-confirm `git status --short --branch` is clean (commit or stash any new WIP on a dedicated checkpoint commit first) and create a migration branch off `main` (e.g., `feat/idle-theme-migration`).

---

## 3. App 1 — `idle-sim-craft` (Pilot #1 — Execution-Ready for Phase 4B)

### 3.1 Live Architecture Audit & Specific Quirks

1. **MSRV & Docker Build Compatibility:**
   - Root `Cargo.toml` currently pins `rust-version = "1.88"`, and `Dockerfile` line 4 uses `FROM rust:1.88-bookworm AS builder`. Both must bump to `1.95` (`FROM rust:1.95-bookworm AS builder`).
   - `Dockerfile` uses single-context `COPY . .` and runs `cargo build --release -p idle-sim-craft-app --no-default-features --features server`. Fetching `https://github.com/IdleThought/idle-theme.git` at `tag = "v0.1.2"` works over plain public HTTPS with zero secrets/BuildKit SSH forwarding because `rust:1.95-bookworm` ships `git` and `ca-certificates`.
   - `idle-theme-dioxus` enables only `["macro", "hooks", "html", "signals"]` with `default-features = false`, keeping the `server` binary completely free of `dioxus/desktop`, `wry`, `tao`, `webkit2gtk`, GTK, and X11 dependencies.
2. **Pre-Mount Dark Flash on Desktop:**
   - `crates/idle-sim-craft-app/src/main.rs:88` hardcodes `.with_background_color((11, 14, 20, 255))`.
   - `crates/idle-sim-craft-app/src/components/shell.rs` applies `data-theme` to `document.documentElement` inside a post-mount `use_effect` via `document::eval`, causing a dark canvas flash when launching with Light mode saved.
3. **Axum LiveView Serving, Double Injection & `COEP: require-corp`:**
   - `coop_coep_headers_middleware` (`crates/idle-sim-craft-app/src/server.rs`) attaches `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Embedder-Policy: require-corp`, and `Cross-Origin-Resource-Policy: same-origin` on every route except `/auth/blablalink-popup`. Zero external font/icon/CSS CDNs may be introduced.
   - **Double CSS injection today:** `get_web_dashboard()` links `<link rel="stylesheet" href="/assets/tokens.css">` and `/assets/components.css`, while `liveview_app_root()` *also* injects `TOKENS_CSS` and `COMPONENTS_CSS` via `document::Style` over `/ws`.
   - **Blablalink Auth Popup isolation:** `get_blablalink_auth_popup()` in `crates/idle-sim-craft-app/src/server.rs` links the external Level Infinite Pass SDK (`common-web.intlgame.com`) and embeds light-mode SDK hex colors (`#3EAFFF`, `#0A001A`, etc.). Extract it verbatim into `crates/idle-sim-craft-app/src/server_auth_popup.rs` so `server.rs` remains strictly clean under `IT001` and `IT010`.
   - **SPA route gap:** `build_router()` omits `/activity`, `/console`, and `/settings` (direct reload returns 404 in Web/Docker mode). Add them alongside `/settings/appearance`.
4. **21 NIKKE Domain Custom Properties:**
   All 21 domain variables currently mixed into `assets/styles/tokens.css` must move cleanly into allowlisted `assets/styles/domain_nikke.css` (with light-mode overrides under `[data-it-kind="light"]`):
   - Cliff status (2): `--status-cliff`, `--status-cliff-bg` *(intentionally excluded from `LEGACY_ALIAS_CSS`)*
   - Burst stages (6): `--burst-1`, `--burst-1-bg`, `--burst-2`, `--burst-2-bg`, `--burst-3`, `--burst-3-bg`
   - Elements (5): `--elem-fire`, `--elem-water`, `--elem-wind`, `--elem-electric`, `--elem-iron`
   - Overload tiers (8): `--ol-standard-bg`, `--ol-standard-text`, `--ol-blue-bg`, `--ol-blue-border`, `--ol-blue-text`, `--ol-black-bg`, `--ol-black-border`, `--ol-black-text`
5. **Existing `xtask` & `AGENTS.md` Caps:**
   - `xtask/src/check_docs.rs` enforces: `AGENTS.md <= 120` lines (currently `37`), every backticked repo-relative path exists on disk, `[workspace].members` matches `AGENTS.md`, `games/*/README.md` linked in `README.md`, zero `#hex` in `rsx!`, and Single-Tooltip inside custom tooltip components.
6. **Existing CSS / Markup Defects to Resolve in Stage 2:**
   - Undefined `var(--accent-soft)` on `.topbar-console-btn.active` (`assets/styles/components.css`).
   - `.btn.btn-sm.btn-icon` resolves to `34px` instead of `30px` because `.btn-icon` appears after `.btn-sm`.
   - `.topbar-job-stop` omits `.btn` (renders unstyled native button chrome).
   - `timeline_modal.rs` emits `risk-danger`/`risk-cliff`/`risk-safe` and `ev-burst`/`ev-defense`/`ev-control`, whereas CSS defines `.risk-high`/`.risk-med`/`.risk-low` and `.ev-b1`/`.ev-b2`/`.ev-b3`/`.ev-status`/`.ev-cover`.
   - Duplicate `.meta-tier-badge` rules and hardcoded `#hex` / `rgba()` literals inside `assets/styles/components.css`.

### 3.2 Exact Repo-Relative Files to Touch

| File / Path | Wave | Change |
| :--- | :---: | :--- |
| `Cargo.toml` | `SC-1` | Bump `rust-version` `1.88` -> `1.95`; add `idle-theme-{core,css,icons,dioxus,check}` under `[workspace.dependencies]` pinned to `tag = "v0.1.2"`. |
| `Dockerfile` | `SC-1` | Bump `FROM rust:1.88-bookworm` -> `FROM rust:1.95-bookworm`; keep single-context `COPY . .` and `--no-default-features --features server`. |
| `AGENTS.md` | `SC-1` | Add concise `idle-theme` UI Guardrail + Stop-and-Propose Protocol section (stays well under `120`-line ceiling; verify every backticked path exists). |
| `ai/AI_UI_CONTRACT.md`, `ai/manifest.json` | `SC-1` | Vendor verbatim from `idle-theme` tag `v0.1.2`. |
| `.idle-theme-check.toml` | `SC-1` / `SC-3` | Stage 1 `compat` config (§3.3); flipped to `strict` in `SC-3`. |
| `xtask/Cargo.toml`, `xtask/src/main.rs`, `xtask/src/check_theme.rs`, `xtask/src/check_docs.rs` | `SC-1` | Add `cargo xtask check-theme` (runs `idle_theme_check::run_lint` + verifies `ai/` contract parity); update `check_docs.rs` usage/docs if needed. |
| `crates/idle-sim-craft-core/Cargo.toml`, `crates/idle-sim-craft-core/src/config.rs` | `SC-1` | Depend on `idle-theme-core`; replace `ThemeMode` field in `AppConfig` with `ThemeConfig` decoded via `LegacyOrCanonicalTheme::into_theme_config(IDLE_SIM_CRAFT_DEFAULTS)`; retain `ThemeMode` compat alias/helper if referenced by tests/API. |
| `crates/idle-sim-craft-app/Cargo.toml` | `SC-1` | Depend on `idle-theme-{core,css,icons,dioxus}` (zero desktop features). |
| `crates/idle-sim-craft-app/src/main.rs` | `SC-1` | Load `AppConfig` + custom `themes/<id>.json` pre-launch; pass `resolved.canvas_rgba_tuple()` into `.with_background_color(...)`; mount `ItThemeProvider` (`legacy_aliases: true` in `SC-1`, `false` in `SC-3`). |
| `crates/idle-sim-craft-app/src/state.rs` | `SC-1` | Add `theme_registry: Signal<ThemeRegistry>` + `set_theme_config`, `save_custom_theme`, `delete_custom_theme`, `reset_theme_defaults`, `resolved_theme()`, and `toggle_theme()` flipping `AppearanceMode::Dark`/`Light`. |
| `crates/idle-sim-craft-app/src/routes.rs` | `SC-1` | Add platform `/settings/appearance` route (keeping `/nikke/settings` Card 4 linking cleanly to it or embedding the same tab). |
| `crates/idle-sim-craft-app/src/screens/appearance.rs` *(new)* | `SC-1` | Host `<ItAppearanceSettingsPanel>` with `IDLE_SIM_CRAFT_DEFAULTS`, persistence callbacks, and status banners. |
| `crates/idle-sim-craft-app/src/screens/settings.rs` | `SC-1` / `SC-2` | Replace Card 4's binary Dark/Light toggle with link/summary or embedded Appearance entry (`SC-1`); migrate icons, tooltips, buttons, and styles (`SC-2`). |
| `crates/idle-sim-craft-app/src/server.rs`, `crates/idle-sim-craft-app/src/server_auth_popup.rs` *(new)* | `SC-1` / `SC-3` | Extract `get_blablalink_auth_popup()` into `server_auth_popup.rs`; add `/assets/idle-theme.css`, `/assets/domain-nikke.css`, `/assets/app.css` routes and `/activity`, `/console`, `/settings`, `/settings/appearance` SPA routes; inject SSR `<style id="it-theme-vars">` + `<html data-it-kind="...">`; pass `inject_base_css: false` in `liveview_app_root()`. |
| `assets/styles/domain_nikke.css` *(new)* | `SC-1` | Isolate all 21 NIKKE domain custom properties (`--status-cliff*`, `--burst-*`, `--elem-*`, `--ol-*`) with dark and `[data-it-kind="light"]` values. |
| `assets/styles/tokens.css`, `assets/styles/components.css` -> `assets/styles/app_*.css` | `SC-1` / `SC-2` / `SC-3` | Move 21 NIKKE vars out of `tokens.css` (`SC-1`); tokenize all colors/dims/z-index/motion, fix CSS defects, and split `components.css` (`2,575` lines) into `<= 350`-line domain modules `app_*.css` (`SC-2`); remove `tokens.css` & `components.css` (`SC-3`). |
| `crates/idle-sim-craft-app/src/components/{shell,topbar,nav_rail,info_tip,timeline_modal}.rs` | `SC-2` | Replace legacy `document::eval` theme sync (handled by `ItThemeProvider`); replace icons with `ItIcon`, `InfoTip` with `ItInfoTip`, raw buttons with `.it-*`; fix `timeline_modal.rs` class mismatches. |
| `crates/idle-sim-craft-app/src/nikke_plugin.rs` | `SC-2` | Replace emoji `icon_key` strings with typed `IconId` (or canonical kebab keys mapped to `IconId` in `NavRail`). |
| `crates/idle-sim-craft-app/src/screens/{activity,console,game_hub,setup_model,nikke_home,roster,char_detail,arena_sim,rivals,h2h_lab,ai_debugger}.rs` | `SC-2` | Migrate all 23 icon/emoji groups to `ItIcon`/`IconId`, eliminate native `title:`, enforce `.it-*` button parity, add `data-it-chart="true"` on the 3 `activity.rs` SVGs. |

### 3.3 Exact `.idle-theme-check.toml`

#### Stage 1 (`compat` — Wave `SC-1`)

```toml
schema_version = 1
app_id = "idle-sim-craft"
legacy_stage = "compat"
scan_paths = [
  "assets/styles",
  "crates/idle-sim-craft-app/src",
  ".cargo/config.toml",
]
ignore_globs = [
  "target/**",
  ".git/**",
  "ai/**",
]
allow_domain_files = [
  "assets/styles/domain_nikke.css",
]
allow_color_files = [
  "crates/idle-sim-craft-app/src/server_auth_popup.rs",
  "assets/styles/components.css", # Stage 1 only; remove in SC-2/SC-3
]
allow_external_url_files = [
  "crates/idle-sim-craft-app/src/server_auth_popup.rs",
]
allow_unsafe_files = [
  "crates/idle-sim-craft-app/src/main.rs",
  "crates/idle-sim-craft-app/src/cpu_temp_pawnio.rs",
  "crates/idle-sim-craft-app/src/dll_loader.rs",
]
allow_vars = [
  "--status-cliff",
  "--status-cliff-bg",
  "--content-max",
  "--content-pad-x",
  "--content-pad-y",
]
allow_var_prefixes = [
  "--burst-",
  "--elem-",
  "--ol-",
]

[rules]
IT002 = "warn" # cleared in SC-2
IT004 = "warn" # cleared in SC-2
IT005 = "warn" # cleared in SC-2
IT006 = "warn" # cleared in SC-2
IT012 = "warn" # components.css split in SC-2; decide legacy screen RS cap before SC-3

[max_lines]
css = 350
rs_main = 150
rs_mod = 120
rs = 400
rs_test = 600
```

> **Note on `scan_paths` and `IT012`:** Pure simulation/data crates (`nikke-pvp-core`, `nikke-pvp-opponents`, `nikke-data`, `idle-sim-craft-llm`, `idle-sim-craft-core`) are intentionally excluded from `scan_paths` so `idle-theme-check` focuses strictly on UI, CSS, and `.cargo/config.toml`. Note that some existing screen files (e.g., `arena_sim.rs` ~2,400+ lines, `settings.rs` ~2,079 lines) exceed `rs = 400`; either decompose them during `SC-2` or list exact repo-relative paths in `allow_long_files` (shipped in `v0.1.1`, §7.1 Gap 4) rather than raising the global cap.

#### Stage 2 (`strict` Diff — Wave `SC-3`)

1. Change `legacy_stage = "compat"` -> `legacy_stage = "strict"`.
2. Delete `"assets/styles/components.css"` from `allow_color_files`.
3. Delete the entire `[rules]` warning-override block.
4. Confirm `cargo xtask check-theme` exits `0` with **`0 errors, 0 warnings`**.

### 3.4 Desktop Anti-Flash, Axum LiveView CSS Serving & COEP Preservation

- **Desktop boot (`main.rs`):**
  1. Open storage (`IDLESIMCRAFT_DATA_DIR` or OS default), load `AppConfig`, and load custom `themes/*.json` into `ThemeRegistry`.
  2. Call `resolve_theme(&config.theme, &registry, IDLE_SIM_CRAFT_DEFAULTS, true)` (no OS dark-mode probe exists in `idle-sim-craft` yet; `FollowWindows` falls back cleanly until a platform probe is added if desired).
  3. Pass `.with_background_color(resolved.canvas_rgba_tuple())` to `dioxus::desktop::Config`, eliminating the dark boot flash on Light mode.
  4. Mount `<ItThemeProvider config={config.theme} registry={registry} defaults={IDLE_SIM_CRAFT_DEFAULTS} inject_base_css={true} legacy_aliases={stage1_only}>` wrapping `<Router::<Route> />`.
- **Axum LiveView (`server.rs`):**
  1. Serve compile-time bundles under `coop_coep_headers_middleware` (`COEP: require-corp`):
     - `GET /assets/idle-theme.css` -> `idle_theme_css::BASE_BUNDLE_CSS` (plus `LEGACY_ALIAS_CSS` strictly during `SC-1`)
     - `GET /assets/domain-nikke.css` -> `include_str!("../../../assets/styles/domain_nikke.css")`
     - `GET /assets/app.css` -> concatenated `assets/styles/app_*.css`
  2. In `get_web_dashboard()`, read the current `ServerContext` `AppConfig` + `ThemeRegistry`, emit `<html lang="en" data-it-kind="{kind}" data-it-theme="{id}" data-it-glass="..." data-it-glow="..." data-it-corners="..." data-it-density="...">`, inline `<style id="it-theme-vars">{emit_theme_css(...)}</style>` for zero-FOUC first paint, and link the 3 `/assets/*.css` stylesheets.
  3. In `liveview_app_root()`, mount `<ItThemeProvider inject_base_css={false} legacy_aliases={false} ...>` so CSS is never duplicated over the `/ws` LiveView channel (only dynamic `<style id="it-theme-vars">` updates when the user changes theme settings).

### 3.5 Legacy Config Migration, Appearance Settings View & 23-Icon Replacement Map

- **Legacy Config Migration (`crates/idle-sim-craft-core/src/config.rs`):**
  - Store `pub theme: ThemeConfig` with a serde deserializer backed by `LegacyOrCanonicalTheme::into_theme_config(IDLE_SIM_CRAFT_DEFAULTS)`.
  - Legacy `"dark"` maps to `AppearanceMode::Dark`, `active_dark_theme_id = "idle-midnight"`, `accent_swatch_id = Some("cyan-pulse")` (preserving `idle-sim-craft`'s existing sky-blue identity), `glass = Crisp`, `glow = Off`, `corners = Modern`, `density = Comfortable`.
  - Legacy `"light"` maps to `AppearanceMode::Light`, `active_light_theme_id = "idle-daylight"`, `accent_swatch_id = Some("cyan-pulse")`.
  - Persist user custom themes atomically at `<data_root>/idle/idle-sim-craft/themes/<id>.json`.
- **Appearance Settings Mount:**
  - Add top-level route `/settings/appearance` so TopBar `⚙` works consistently from `/`, `/setup/model`, `/activity`, `/console`, and `/nikke/*` (and add a direct link/tab from `/nikke/settings` replacing Card 4's binary Dark/Light toggle).
  - Host `<ItAppearanceSettingsPanel>` wired to `AppContext` (`on_change` persists `config.json`, `on_save_custom` / `on_delete_custom` manage `themes/<id>.json`, `on_reset_defaults` restores `IDLE_SIM_CRAFT_DEFAULTS`). Keep the TopBar Sun/Moon icon button toggling between `AppearanceMode::Dark` and `AppearanceMode::Light`.
- **23 Audited Icon / Emoji Replacement Map:**
  *(App-owned brand assets `assets/icons/app/*` and `assets/icons/games/nikke.svg` remain app-owned; the 3 live telemetry SVGs in `screens/activity.rs` keep `data-it-chart="true"`.)*

| # | Legacy Glyph / Source | Affected File(s) | Canonical Replacement |
| :---: | :--- | :--- | :--- |
| 1 | `☀` / `🌙` theme toggle | `components/topbar.rs` | `ItIcon { id: IconId::Sun }` / `IconId::Moon` |
| 2 | `⚡` compute pill | `components/topbar.rs` | `ItIcon { id: IconId::Zap }` |
| 3 | `●` / `○` status dots | `topbar.rs`, `nikke_plugin.rs`, `nikke_home.rs`, `activity.rs`, `ai_debugger.rs`, `console.rs` | CSS `.it-dot` (`ItStatusDot`) |
| 4 | `✕` stop / close / dismiss | `topbar.rs`, `timeline_modal.rs`, `arena_sim.rs`, `rivals.rs`, `activity.rs` | `ItIcon { id: IconId::Close }` / `IconId::XCircle` |
| 5 | `>_` app console | `components/topbar.rs` | `ItIcon { id: IconId::Terminal }` |
| 6 | `⚙` settings / setup | `topbar.rs`, `nikke_plugin.rs`, `setup_model.rs`, `rivals.rs` | `ItIcon { id: IconId::Settings }` |
| 7 | `⇄` / `↔` rail toggle & swap | `nav_rail.rs`, `h2h_lab.rs` | `ItIcon { id: IconId::PanelLeft }` (rail) / `IconId::ArrowLeftRight` (swap) |
| 8 | `🏠` Home nav | `nikke_plugin.rs` | `ItIcon { id: IconId::Home }` |
| 9 | `👥` Roster nav | `nikke_plugin.rs`, `nikke_home.rs` | `ItIcon { id: IconId::Users }` |
| 10 | `⚔` Arena Sim nav | `nikke_plugin.rs`, `nikke_home.rs`, `arena_sim.rs` | `ItIcon { id: IconId::Swords }` |
| 11 | `🎯` Server Rivals / target | `nikke_plugin.rs`, `arena_sim.rs` | `ItIcon { id: IconId::Crosshair }` |
| 12 | `🧪` H2H Lab | `nikke_plugin.rs`, `nikke_home.rs`, `arena_sim.rs`, `rivals.rs` | `ItIcon { id: IconId::Flask }` |
| 13 | `🧠` AI Debugger | `nikke_plugin.rs` | `ItIcon { id: IconId::Brain }` |
| 14 | Italic `i` info trigger / `ℹ` | `components/info_tip.rs`, `arena_sim.rs` | `ItInfoTip` (`IconId::Info`) |
| 15 | `⚠` warning | `timeline_modal.rs`, `arena_sim.rs`, `h2h_lab.rs`, `ai_debugger.rs` | `ItIcon { id: IconId::AlertTriangle }` |
| 16 | `⏸` / `▶` / `■` playback/jobs | `timeline_modal.rs`, `setup_model.rs`, `nikke_home.rs`, `arena_sim.rs`, `h2h_lab.rs`, `activity.rs`, `console.rs` | `IconId::Pause` / `IconId::Play` / `IconId::Stop` |
| 17 | `→` / `←` / `↑` / `↓` arrows | `setup_model.rs`, `game_hub.rs`, `nikke_home.rs`, `roster.rs`, `char_detail.rs`, `arena_sim.rs`, `rivals.rs`, `h2h_lab.rs`, `settings.rs`, `ai_debugger.rs`, `activity.rs` | `IconId::ArrowRight` / `ArrowLeft` / `ArrowUp` / `ArrowDown` |
| 18 | `⬇` / `⬆` / `📁` / `💾` | `setup_model.rs`, `nikke_home.rs`, `settings.rs`, `arena_sim.rs`, `rivals.rs` | `IconId::Download` / `Upload` / `FolderOpen` / `Save` |
| 19 | `🔐` / `🛡` auth & safety | `nikke_home.rs`, `settings.rs`, `arena_sim.rs` | `IconId::KeyRound` / `IconId::Lock` / `IconId::ShieldCheck` |
| 20 | `✓` / `↻` / `🗑` / `📋` | `nikke_home.rs`, `arena_sim.rs`, `rivals.rs`, `h2h_lab.rs`, `settings.rs`, `ai_debugger.rs`, `activity.rs`, `console.rs` | `IconId::Check` / `Refresh` / `Trash` / `Copy` |
| 21 | `★` / `🎲` / `🏆` / `📌` / `📜` / `🔁` | `roster.rs`, `char_detail.rs`, `arena_sim.rs`, `h2h_lab.rs`, `settings.rs`, `ai_debugger.rs` | `IconId::StarFilled` / `Dice` / `Trophy` / `Pin` / `ScrollText` / `Repeat` |
| 22 | `📊` / `📈` / `🌡` | `arena_sim.rs`, `h2h_lab.rs`, `activity.rs` | `IconId::BarChart` / `LineChart` / `Thermometer` |
| 23 | `+` / `−` (and ASCII `-`) | `game_hub.rs`, `arena_sim.rs`, `rivals.rs`, `settings.rs` | `IconId::Plus` / `IconId::Minus` |

*(Text abbreviations/math symbols kept as text, not UI icons: `Δ` stat delta, `∞` cap label, timeline lane single-char event codes `1/2/3/T/I/D/C/S/B/F` if verified non-banned by `IT004`.)*

### 3.6 Execution Waves & Verification Gates (`idle-sim-craft`)

- **Wave `SC-1` — Toolchain, Stage 1 `compat`, AI Guardrails & Appearance Settings:**
  - Bump `rust-version = "1.95"` + `Dockerfile` `rust:1.95-bookworm`.
  - Add `idle-theme-{core,css,icons,dioxus,check}` (`tag = "v0.1.2"`).
  - Vendor `ai/AI_UI_CONTRACT.md` + `ai/manifest.json`, update `AGENTS.md`, add Stage 1 `.idle-theme-check.toml`, wire `cargo xtask check-theme`.
  - Create `assets/styles/domain_nikke.css` (21 NIKKE vars) and extract `src/server_auth_popup.rs`.
  - Migrate `AppConfig::theme` via `LegacyOrCanonicalTheme`, wire `canvas_rgba_tuple()`, mount `ItThemeProvider` (`legacy_aliases: true` on desktop, `inject_base_css: false` in LiveView), add `/settings/appearance` with `<ItAppearanceSettingsPanel>`, add missing `/activity`, `/console`, `/settings`, `/settings/appearance` Axum routes.
  - **Gates:**
    - `cargo fmt --all -- --check`
    - `cargo clippy --workspace --all-targets -- -D warnings`
    - `cargo test --workspace` (including new unit tests for legacy `"dark"`/`"light"` -> `cyan-pulse` `ThemeConfig` migration and SSR headers)
    - `cargo xtask check-docs`
    - `cargo xtask check-theme` (`0 errors`; only Stage 1 warnings allowed)
    - `cargo xtask check-wasm`
    - `cargo build --release -p idle-sim-craft-app --no-default-features --features server`
- **Wave `SC-2` — 23 Icons, Single-Tooltip, Button Parity & CSS Tokenization/Split:**
  - Replace all 23 icon/emoji groups across `components/` and `screens/` with `ItIcon`/`IconId`/`ItStatusDot`/`ItInfoTip`.
  - Remove native `title:` attributes, enforce `.it-*` button classes (fixing `.topbar-job-stop` and `.btn.btn-sm.btn-icon`), fix `timeline_modal.rs` class mismatches, fix undefined `var(--accent-soft)`, dedupe `.meta-tier-badge`, and add `data-it-chart="true"` on the 3 `activity.rs` SVGs.
  - Replace raw colors/dimensions/z-index/motion in `assets/styles/components.css` with `--it-*` tokens and split into `<= 350`-line `assets/styles/app_*.css` modules.
  - **Gates:** Same Cargo/`xtask` gates as `SC-1`, with `IT002`, `IT004`, `IT005`, `IT006` returning `0` diagnostics before flipping to `strict`.
- **Wave `SC-3` — Stage 2 `strict` Cutover, Headless Purity & Docker Verification:**
  - Set `legacy_aliases: false` on desktop/LiveView, remove `LEGACY_ALIAS_CSS` from `/assets/idle-theme.css`, delete legacy `tokens.css` & `components.css`, flip `.idle-theme-check.toml` to `legacy_stage = "strict"`, remove Stage 1 `[rules]` overrides and `components.css` allowlist.
  - **Gates:**
    - `cargo xtask check-theme` exits `0` with **`0 errors, 0 warnings`**.
    - `cargo tree -p idle-sim-craft-app --no-default-features --features server` confirms zero `wry`, `tao`, `dioxus-desktop`, `webkit2gtk`, or GTK/X11 crates.
    - `docker build -t idle-sim-craft:theme-check .` succeeds cleanly with zero secrets/tokens and zero Node.js.
    - Probe live server container: verify `GET /` and `GET /assets/idle-theme.css` return HTTP `200` with `cross-origin-embedder-policy: require-corp`, `cross-origin-opener-policy: same-origin`, and `cross-origin-resource-policy: same-origin`; verify `/settings/appearance` reload returns HTTP `200`.
    - Desktop smoke test: persist Light theme, restart app, confirm zero dark pre-mount boot flash.

---

## 4. App 2 — `idle-sync` (Pilot #2 — Tauri `2.13.1` + Vanilla TS / Vite)

### 4.1 Live Architecture Audit & Specific Quirks

- **Stack:** `tauri 2.13.1` + Vanilla TS `5.9.3` / Vite `6.4.6` (`apps/idle-sync-desktop/ui/package.json`). Two Vite HTML entries (`index.html`: 13 CSS files; `toast.html`: 3 CSS files). No `beforeBuildCommand` in `tauri.conf.json` — `npm run build` runs explicitly inside `apps/idle-sync-desktop/ui/`.
- **No `xtask` yet:** Must introduce a lightweight pure-Rust `xtask` crate + `.cargo/config.toml` (`[alias] xtask = "run --package xtask --"`).
- **Coupled Multi-WebView Layout Geometry:** 6 CSS layout variables (`--chrome-height: 44px`, `--pairing-banner-height: 44px`, `--waiting-strip-height: 40px`, `--browse-strip-height: 40px`, `--slideover-width: 340px`, `--settings-rail-width: 220px`) mirror Rust constants in `apps/idle-sync-desktop/src/webview_bounds.rs`. Prefix as `--is-*` and allowlist in `.idle-theme-check.toml`.
- **External YouTube Child WebView Pill:** `.idlesync-q-pill` lives inside `crates/idle-sync-platforms/src/scripts/youtube_browse_bridge.js` (isolated DOM, zero IPC access to `get_theme_bundle`, Trusted-Types-safe). Allowlist this file as domain-scoped.
- **Swatch #10 (`lime-spark`):** Persisted in `config.json`, `peers.json`, and `groups.json`. `idle-theme-core` retains both `lime-spark` and `mint-frost` (`11` swatches total).
- **Defaults & Existing CSS Bugs:** `IDLE_SYNC_DEFAULTS` preserves `GlassIntensity::Crisp` (`0px` blur, gaming-safe), `AmbientGlowLevel::Subtle`, `CornerStyle::Modern`, `Density::Comfortable` (with compact `44px` top bar). Stage 2 fixes unwired `[data-glow="off"]` in `layout.css`, `:disabled` cascade override in `chrome.css`, and non-square `.chrome-btn.is-icon` sizing (`28×24px` / `26×28px`).
- **Caps (`AGENT.md`):** Production `.rs <= 400`, `lib.rs`/`mod.rs <= 120`, `main.rs <= 150`, `.ts`/`.js <= 300`, `.css <= 350`, test `.rs <= 450`.

### 4.2 Exact Repo-Relative Files & Deterministic Bridge Workflow

- **Generated `ts/` Bridge (zero hand-edited duplicates):** `cargo xtask export-ts` writes deterministically via `idle_theme_check::export_ts_bridge` into `apps/idle-sync-desktop/ui/src/theme/`:
  - `idle-theme.css` (`--legacy-aliases` in Stage 1; removed in Stage 2)
  - `idle-theme-toast.css` (focused bundle for `toast.html`)
  - `tokens.ts`, `icons.ts`, `theme_types.ts`, `theme_apply.ts`
  - `cargo xtask check-theme` asserts byte-for-byte parity with `export_ts_bridge(..., check_only = true)` so manual edits to generated bridge files fail CI immediately.
- **Key Files to Touch:**
  - `Cargo.toml`, `.cargo/config.toml` *(new)*, `xtask/{Cargo.toml,src/main.rs}` *(new)*, `.idle-theme-check.toml` *(new)*, `AGENT.md`, `ai/{AI_UI_CONTRACT.md,manifest.json}` *(new)*.
  - `crates/idle-sync-core/Cargo.toml`, `crates/idle-sync-core/src/themes/*` (delegate palette/registry/WCAG/swatch math to `idle-theme-core` + `idle-theme-css`, keeping `config.json`, `themes/<id>.json`, `peers.json`, `groups.json` backward compatible via `v0.1.1` `builtin` serde alias, §7.1).
  - `apps/idle-sync-desktop/src/{app_state.rs,commands/settings_themes.rs}` (emit `idle-theme-css` vars + `ThemeBundle` matching `ts/theme_types.ts` across `"shell"` and `"toast-*"` windows).
  - `apps/idle-sync-desktop/ui/index.html`, `toast.html`, `src/theme/*` *(generated)*, `src/theme_apply.ts` (delegate to generated `theme/theme_apply.ts`), `src/dom.ts` (delegate `paperPlaneIcon` to `createItIcon("send", "xs")`).
  - `apps/idle-sync-desktop/ui/src/views/settings_themes.ts` + `settings_theme_studio.ts` -> split into `<= 300`-line `settings_appearance_*.ts` views implementing all 9 canonical `ItAppearanceSettingsPanel` sections (including both `lime-spark` and `mint-frost` swatches).
  - All 23 icon/emoji usages across `topbar.ts`, `home.ts`, `waiting_strip.ts`, `toast.ts`, `browse_strip.ts`, `settings_shell.ts`, `settings_general.ts`, `drawer_controller.ts`, `connection_info.ts`, `slideover_*.ts`, `queue_item_card.ts`, `inbox_item_card.ts`, `color_picker.ts` -> `createItIcon(...)` (keeping `icons/32x32.png`, `128x128.png`, `icon.ico` app-owned).
  - `apps/idle-sync-desktop/ui/src/*.css` (migrate `--chrome-height` etc. -> `--is-*`, drop duplicated token/control CSS, fix `[data-glow="off"]`, `:disabled`, and `.is-icon` bugs).

### 4.3 Exact `.idle-theme-check.toml` (`idle-sync`)

```toml
schema_version = 1
app_id = "idle-sync"
legacy_stage = "compat" # flip to "strict" in Wave IS-2
scan_paths = [
  "apps/idle-sync-desktop/ui/src",
  "apps/idle-sync-desktop/ui/index.html",
  "apps/idle-sync-desktop/ui/toast.html",
  "apps/idle-sync-desktop/src",
  "crates/idle-sync-platforms/src/scripts",
  ".cargo/config.toml",
]
ignore_globs = [
  "target/**",
  ".git/**",
  "ai/**",
  "apps/idle-sync-desktop/ui/node_modules/**",
  "apps/idle-sync-desktop/ui/dist/**",
]
allow_svg_files = [
  "apps/idle-sync-desktop/ui/src/theme/icons.ts",
]
allow_domain_files = [
  "crates/idle-sync-platforms/src/scripts/youtube_browse_bridge.js",
]
allow_unsafe_files = [
  "apps/idle-sync-desktop/src/win32_*.rs",
  "apps/idle-sync-desktop/src/webview_env.rs",
]
allow_var_prefixes = [
  "--is-",
]

[rules] # remove entire block in Wave IS-2
IT002 = "warn"
IT004 = "warn"
IT005 = "warn"
IT006 = "warn"

[max_lines]
css = 350
rs_main = 150
rs_mod = 120
rs = 400
rs_test = 450
```

> **Note on `ts/` bridge files under `IT001`/`IT002`/`IT012`:** During Wave `IS-1`, verify whether `apps/idle-sync-desktop/ui/src/theme/tokens.ts` (generated hex table) and `idle-theme.css` (generated bundle) need explicit `allow_token_files` / `ignore_globs` entries alongside `allow_svg_files = [".../theme/icons.ts"]` because `export-ts` output is verified deterministically by SHA-256 rather than hand-edited.

### 4.4 Execution Waves & Verification Gates (`idle-sync`)

- **Wave `IS-1` (Stage 1 `compat` + Bridge + IPC + 9-Section TS Appearance View):** Add `xtask`, `.cargo/config.toml`, `ai/`, `AGENT.md` guardrails, `.idle-theme-check.toml`, `idle-theme-{core,css,icons,check}`, generate `ui/src/theme/*` (`--legacy-aliases`), wire Rust IPC `ThemeBundle` + `IDLE_SYNC_DEFAULTS`, ship 9-section TS appearance view with all 11 swatches (`lime-spark` + `mint-frost`).
- **Wave `IS-2` (23 Icons + CSS Cleanup + Stage 2 `strict`):** Replace all 23 icon/emoji usages with `createItIcon(...)`, rename 6 layout vars to `--is-*`, fix `[data-glow="off"]`, `:disabled`, and `.is-icon` bugs, re-export `ui/src/theme/*` without `--legacy-aliases`, flip `legacy_stage = "strict"`, remove `[rules]` overrides.
- **Gates (both waves):**
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace` (verify `config.json`, `themes/<id>.json`, `peers.json`, `groups.json` round-trip)
  - `cargo xtask check-theme` (`0 errors, 0 warnings` in `IS-2`, plus byte-for-byte `ts/` & `ai/` check)
  - In `apps/idle-sync-desktop/ui/`: `npm run typecheck && npm run build && npm test`
  - Verify both `dist/index.html` and `dist/toast.html` bundles load `idle-theme*.css` cleanly; run `cargo run --release -p idle-sync-desktop -- --diag-hibernation`.

---

## 5. App 3 — `idle-resource` (Dioxus Desktop + Pure-Rust Win32 Tray/Taskbar)

### 5.1 Live Architecture Audit & Specific Quirks

- **Zero-Node / Zero-Docker Enforcement:** `xtask/src/checks/hygiene.rs` bans `package.json`, `node_modules`, `Dockerfile`, and `docker-compose.yml`. `idle-theme` complies 100% (pure Rust crates).
- **`--tray-only` RAM Budget (`<= 18 MiB`):** `idle-resource-core` must depend on `idle-theme-core` with default minimal surface (`serde` + `thiserror`, `json` only where custom theme JSON load/save runs) — zero Dioxus, WebView2, Tokio, or Win32 deps pulled into the core crate.
- **3 Live `VibeTweaks` Propagation Bugs Identified:**
  1. `crates/idle-resource-app/src/state/context.rs:306` (`sync_tray_state()`): passes `self.active_theme().palette` instead of `resolved.effective_palette`.
  2. `crates/idle-resource-app/src/app_init/bootstrap.rs` (`resolve_initial_visuals()`): passes `resolve_active(...).palette.clone()`.
  3. `crates/idle-resource-app/src/tray/tray_only.rs` (`resolve_palette()`): passes `resolve_active(...).palette.clone()`.
  Fix all 3 to pass `ResolvedTheme::effective_palette()` so `oled_pure_black`, `accent_swatch_id`, `accent_override`, and `ChartColorMode::Monochrome` update Win32 GDI/SDF tray icons and taskbar strips live.
- **10-Theme Hex Drift & 8 Legacy Accent Presets:** Resolve all 10 overlapping themes onto canonical WCAG-hardened `idle-theme-core` hexes (`idle-midnight` accent `#38bdf8` -> `#2dd4bf` default, or `accent_swatch_id: Some("cyan-pulse")` if migrating existing configs visually). Map the 8 single-hex `QUICK_ACCENT_PRESETS` (`crates/idle-resource-core/src/theme/color.rs`) via `idle_theme_core::resolve_legacy_swatch_hex()` / `resolve_legacy_swatch()`.
- **Series & Legacy CSS Fixes:** Retain `series_cpu`..`series_pinned` serde compatibility via `ThemePalette` aliases and `SeriesNamespace::Telemetry`. Clean up 7 undefined CSS tokens/classes (`--shadow-md`, `.btn-sm`, `.btn-primary`, `.btn.is-pinned-active`, `.badge-info`, `.badge-muted`, `.chart-grid-line`).
- **Existing `xtask` (`11` gates):** `xtask/src/checks/mod.rs` already runs zero-hex, Single-Tooltip, safety isolation, modularity caps (`350`/`150`/`120`/`400`/`600`), `//!` headers, and `SPEC.md` living-doc sync. Update `SPEC.md` + Decision Log §11 alongside every wave.

### 5.2 Exact Repo-Relative Files & `.idle-theme-check.toml`

- **Key Files to Touch:**
  - `Cargo.toml`, `.idle-theme-check.toml` *(new)*, `AGENTS.md`, `SPEC.md` (+ §11 ADR entry), `ai/{AI_UI_CONTRACT.md,manifest.json}` *(new)*.
  - `xtask/Cargo.toml`, `xtask/src/checks/mod.rs`, `xtask/src/checks/theme.rs` (invoke `idle_theme_check::run_lint` directly inside `cargo xtask check-docs`).
  - `crates/idle-resource-core/Cargo.toml`, `crates/idle-resource-core/src/{config/polling.rs,theme/*}` (delegate to `idle-theme-core`; migrate 8 legacy presets via `resolve_legacy_swatch_hex()`; preserve `series_cpu`..`series_pinned` JSON compatibility).
  - `crates/idle-resource-app/Cargo.toml`, `crates/idle-resource-app/src/state/{context.rs,theme_actions.rs}`, `app_init/bootstrap.rs`, `tray/tray_only.rs` (fix all 3 `VibeTweaks` tray/taskbar propagation sites).
  - `crates/idle-resource-app/src/components/shell/{app_shell.rs,styles.rs,icons.rs,topbar.rs,topbar_menus.rs,sidebar.rs,footer.rs}` (mount `ItThemeProvider` with `IDLE_RESOURCE_DEFAULTS` + `SeriesNamespace::Telemetry`, apply `ItDensityZone(Compact)` for Mini HUD mode, migrate SVGs/Unicode to `ItIcon`).
  - `crates/idle-resource-app/src/screens/settings/{appearance.rs,theme_editor.rs}` (replace with `<ItAppearanceSettingsPanel>`), plus all 29 audited icon sites (`widget_picker.rs`, `info_tip.rs`, `process_table/*`, `pinned_bar.rs`, `layout_modes.rs`, `taskbar_widgets.rs`, `taskbar_preview.rs`, 33 `<select>` chevrons, `cards_*.rs`, `throughput.rs`, `network.rs`, `tray.rs`, `connections.rs`, `tracks.rs`).
  - `assets/styles/*.css` (migrate onto `--it-*` / `.it-*`, fix 7 undefined classes, keep `<= 350` lines each).

```toml
schema_version = 1
app_id = "idle-resource"
legacy_stage = "compat" # flip to "strict" in Wave IR-2
scan_paths = [
  "assets/styles",
  "crates/idle-resource-app/src",
  ".cargo/config.toml",
]
ignore_globs = [
  "target/**",
  ".git/**",
  "ai/**",
]
allow_color_files = [
  "crates/idle-resource-app/src/tray/renderer/**",
  "crates/idle-resource-app/src/tray/taskbar_renderer/**",
]
allow_unsafe_files = [
  "crates/idle-resource-collectors/src/platform/windows/**",
  "crates/idle-resource-app/src/tray/**",
]
allow_var_prefixes = [
  "--series-",
]

[rules] # remove entire block in Wave IR-2
IT002 = "warn"
IT004 = "warn"
IT005 = "warn"
IT006 = "warn"

[max_lines]
css = 350
rs_main = 150
rs_mod = 120
rs = 400
rs_test = 600
```

### 5.3 Execution Waves & Verification Gates (`idle-resource`)

- **Wave `IR-1` (Stage 1 `compat` + Core Delegation + Tray `VibeTweaks` Fix + Settings Panel):** Wire `idle-theme` crates (`tag = "v0.1.2"`, §7.1 Gap 2 resolved), `.idle-theme-check.toml`, `ai/`, `AGENTS.md`/`SPEC.md`, integrate `idle_theme_check::run_lint` into `cargo xtask check-docs`, fix the 3 `effective_palette()` tray/taskbar sites, mount `ItThemeProvider` (`legacy_aliases: true`) + `<ItAppearanceSettingsPanel>`.
- **Wave `IR-2` (29 Icons + 7 CSS Fixes + Stage 2 `strict` + Soak):** Migrate all 29 audited icons to `ItIcon`/`IconId`/`ItInfoTip` (adding `data-it-chart="true"` to telemetry/timeline/preview SVGs, keeping `app_icon.ico`/`app_icon_rgba.bin` app-owned), remove `LEGACY_ALIAS_CSS`, flip `legacy_stage = "strict"`, verify `SPEC.md` §11 sync.
- **Gates:**
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace` (incl. legacy 8-swatch & `series_cpu`..`series_pinned` round-trip tests)
  - `cargo xtask check-docs` (`0 errors, 0 warnings` from both native checks and `idle-theme-check`)
  - `cargo xtask soak --duration-secs 60` (verify `--tray-only` RAM `<= 18 MiB`, active core RAM `<= 25 MiB`, tray-only CPU `<= 0.2%`)

---

## 6. App 4 — `idle-market` (Dioxus Desktop + Dual-Profile KIT Compliance)

### 6.1 Live Architecture Audit & Specific Quirks

- **Exact `[workspace.dependencies]` Count (`== 19`):** Live root `Cargo.toml` has exactly **`19`** entries under `[workspace.dependencies]`, and that count is hard-asserted in **two** places:
  1. `crates/idle-market-app/src/dress_rehearsal/static_hygiene.rs:522` (`self.dep_count == 19`)
  2. `crates/idle-market-app/src/dress_rehearsal/suite_v2_8_b_and_v2_9_a.rs:604` (`dep_count == 19`, `INV-91`)
  Line `523` of `static_hygiene.rs` also asserts `self.forbid_unsafe_count == 7` (all 7 crate roots carry `#![forbid(unsafe_code)]`).
- **3-Plane Blur / `IT008` Parity:** `check_nested_backdrop_filter()` (`static_hygiene.rs`) and `INV-91` (`suite_v2_8_b_and_v2_9_a.rs`) assert `.shutdown-overlay` has no `backdrop-filter`, rules after `/* v3.1.0` add no `backdrop-filter:`, and `SlideToConfirm` inside `shell/` and `live_unlock_modal/` passes `floating_glass: false`.
- **Dual-Profile `AppSettings` Schema:** `crates/idle-market-core/src/config/{defaults.rs,ui_daemon.rs}` stores `standard_theme_id`, `kit_theme_id`, `standard_accent_override`, `kit_accent_override`, `glass_intensity`, `ambient_glow`, `corner_style`, `ui_density`, `theme.kit_dark_theme_id`, `theme.kit_light_theme_id`, and `plain_english_mode`. Preserve 100% backward-compatible deserialization of `settings.json` and `themes/<id>.json`.
- **Strict Co-Update & Manifest Parity:** Every added/renamed/deleted file must update `docs/knowledge/99_COVERAGE_MANIFEST.md` (`100%` `git ls-files` parity), `docs/knowledge/01_WORKSPACE_SAFETY_SECRETS_AND_HYGIENE.md`, `docs/knowledge/07_RESEARCH_WFO_DOCTOR_UX_AND_DAEMON.md`, `AGENT.md`, and append a new ADR (`ADR-101`) to `08_DRESS_REHEARSAL_SOAK_AND_DECISION_LEDGER.md`.
- **Zero-Knob Law:** `screens/strategy_lab/` must retain `0` `<input` occurrences (checked by `static_hygiene.rs`).
- **Print Report Exception:** `crates/idle-market-core/src/kit_report/html.rs` embeds standalone light print CSS (`KIT_REPORT_CSS`) with raw hex colors and must be allowlisted in `.idle-theme-check.toml`.
- **Prerequisite `idle-theme` `v0.1.1` Release (Resolved):** §7.1 Gaps 2 & 3 (`builtin` serde alias + dual-profile `disabled` lockout / per-profile callbacks) are resolved in `v0.1.1`.

### 6.2 Dependency-Count Update, Guardrail Wiring & `.idle-theme-check.toml`

- **Updating `[workspace.dependencies]` (`19` -> `24`):**
  - Adding `idle-theme-core`, `idle-theme-css`, `idle-theme-icons`, `idle-theme-dioxus`, and `idle-theme-check` (`default-features = false`) brings `[workspace.dependencies]` from **`19`** to **`24`**.
  - Update **both** `static_hygiene.rs:522` and `suite_v2_8_b_and_v2_9_a.rs:604` from `19` -> `24`, plus `AGENT.md` Invariant #12, `01_WORKSPACE_SAFETY_SECRETS_AND_HYGIENE.md`, and `ADR-101`.
- **Wiring `idle-theme-check` (Prefer Zero-New-Crate Option):**
  - Add `crates/idle-market-core/tests/theme_guardrails.rs` invoking `idle_theme_check::run_lint` automatically during `cargo test --workspace` (matching `architecture_hygiene.rs` and `utf8_hygiene.rs`). This keeps the workspace at `7/7` crates and `forbid_unsafe_count == 7` unchanged!
  - *(Alternative if a CLI task is later desired: add `#![forbid(unsafe_code)]` `xtask` and update `forbid_unsafe_count == 7 -> 8` plus `00_INDEX_AND_SYSTEM_MAP.md`.)*
- **Dual-Profile `ItAppearanceSettingsPanel` Configuration:**
  - Defaults: `IDLE_MARKET_DEFAULTS` (`Liquid`, `Subtle`, `Modern`, `Comfortable`, `supports_dual_profile: true`).
  - Series namespace: `SeriesNamespace::Market` (8 allowlisted `--series-{price,vwap,bull,spy,shadow,volume,bear,signal}` vars).
  - Display label overrides: `"kit-violet-dark" => "KIT Violet (31d Compliance)"`, `"kit-violet-light" => "KIT Violet Daylight (31d)"`.
  - Keep `Plain English: ON/OFF` toggle alongside the panel header, wire `enforce_distinct_profile_themes`, `Swap Themes`, and per-profile `standard_accent_override` / `kit_accent_override`.

```toml
schema_version = 1
app_id = "idle-market"
legacy_stage = "compat" # flip to "strict" in Wave IM-2
scan_paths = [
  "assets/styles",
  "crates/idle-market-app/src",
  "crates/idle-market-core/src",
  ".cargo/config.toml",
]
ignore_globs = [
  "target/**",
  ".git/**",
  "ai/**",
  "sidecars/**",
]
allow_color_files = [
  "crates/idle-market-core/src/kit_report/html.rs",
  "assets/styles/components.css", # Stage 1 only; remove after split in IM-2
]
allow_layout_files = [
  "crates/idle-market-core/src/kit_report/html.rs",
]
allow_var_prefixes = [
  "--series-",
]

[rules] # remove entire block in Wave IM-2
IT002 = "warn"
IT004 = "warn"
IT005 = "warn"
IT006 = "warn"
IT012 = "warn"

[max_lines]
css = 350
rs_main = 120
rs_mod = 600 # matches dress_rehearsal/mod.rs standing cap
rs = 900     # matches architecture_hygiene.rs PROD_FILE_HARD_CAP_LOC
rs_test = 1000
```

### 6.3 Execution Waves & Verification Gates (`idle-market`)

- **Wave `IM-1` (Stage 1 `compat` + Dep Count `19`->`24` + Dual-Profile Panel + Knowledge Sync):** Pin `idle-theme` `v0.1.2`, update both `== 19` checks to `== 24`, add `theme_guardrails.rs`, `.idle-theme-check.toml`, `ai/`, `AGENT.md` rules, mount `ItThemeProvider` (`legacy_aliases: true`, `IDLE_MARKET_DEFAULTS`, `SeriesNamespace::Market`, `theme_label_overrides`), swap `screens/settings/appearance_{studio_tab,typography_card}.rs` onto `<ItAppearanceSettingsPanel>` keeping `Plain English` & `settings.json` / `themes/<id>.json` compatibility, update `99_COVERAGE_MANIFEST.md` & `ADR-101`.
- **Wave `IM-2` (29 Icons + `components.css` Split + `IT008` + Stage 2 `strict`):** Replace all 29 audited icon usages (`sidebar.rs`, `topbar.rs`, `glossary_term.rs`, `slide_to_confirm.rs`, `repair_modal.rs`, `onboarding/*`, `live_unlock_modal/*`, `glass_brain/*`, `screens/*`, `.shutdown-spinner` -> `ItSpinner`; keep `assets/icons/*` & `data-it-chart="true"` on Candlestick + `EquityCurveChart`), decompose `components.css` (`7,169` lines) into `<= 350`-line `assets/styles/domain_*.css` modules fixing `.btn-xs`/`.btn-sm` and duplicate modal/button classes, ensure `IT008` + `static_hygiene.rs` `check_nested_backdrop_filter()` both pass with `floating_glass: false` intact, remove `LEGACY_ALIAS_CSS`, flip `legacy_stage = "strict"`, re-sync `99_COVERAGE_MANIFEST.md`.
- **Gates:**
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace --features idle-market-app/dev-smoke-harness` (runs `architecture_hygiene`, `utf8_hygiene`, and `theme_guardrails` -> `0 errors, 0 warnings`)
  - `cargo run --release -p idle-market-app --features dev-smoke-harness -- --dress-rehearsal` (passes `INV-91` and `INV-192`)
  - Verify `99_COVERAGE_MANIFEST.md` stays at `100%` `git ls-files` parity and `screens/strategy_lab/` stays at `0` `<input` tags.

---

## 7. Risk Matrix, `v0.1.1` / `v0.1.2` Upstream Backlog & Acceptance Criteria

### 7.1 Live Gaps Discovered (Resolved in `v0.1.1` & `v0.1.2`)

| # | Location in `idle-theme` | Gap Found During Read-Only Inspection | Status | Resolution in `v0.1.1` |
| :---: | :--- | :--- | :---: | :--- |
| **1** | `xtask/src/xtask_tests.rs:216` (`release_prep_runs_read_only_on_workspace_root`) | Called `run_release_prep(&root, None, true)`, which failed once `v0.1.0` was tagged (`8/10`). | **Resolved in `v0.1.1`** | Runs dry-run against synthetic future version `99.99.99` and adds `release_prep_detects_existing_tags_read_only` covering `check_tag_available` + `is_tag_list_empty`. |
| **2** | `crates/idle-theme-core/src/palette.rs` (`ThemeDefinition::is_builtin`) | Missing `#[serde(alias = "builtin")]` for legacy `themes/<id>.json` payloads. | **Resolved in `v0.1.1`** | Added `#[serde(default, alias = "builtin")]` on `ThemeDefinition::is_builtin` plus round-trip and import normalization tests in `serde_compat_tests.rs`. |
| **3** | `crates/idle-theme-dioxus/src/settings/{dual_profile.rs,panel.rs,panel_helpers.rs,gallery.rs}` | Dual-profile `"In use by ..."` cards lacked `disabled` / `aria-disabled` lockout and typed per-profile callbacks. | **Resolved in `v0.1.1`** | Added `disabled` + `aria-disabled="true"` + click guard + CSS disabled styling, `ItDualProfileState` light/accent/enforcement fields, `on_select_theme_for_profile` + `on_change_profile_accent`, Studio View 6 wiring, and `settings_dual_profile_tests.rs`. |
| **4** | `crates/idle-theme-check/src/{config.rs,model.rs,rules/runner.rs,rules/safety_arch.rs}` (`IT012`) | `LintConfig` supported global `[max_lines]` only with no exact-path exemption list. | **Resolved in `v0.1.1`** | Added `allow_long_files: Vec<String>` with strict exact repo-relative file path validation (rejecting `*`, `?`, `[`, `]`, `{`, `}`, absolute paths, directories, and `..`) while keeping root `.idle-theme-check.toml` empty. |

#### `v0.1.2` Fixes (From `idle-sim-craft` Waves `SC-1` & `SC-2`)

| # | Location in `idle-theme` | Issue Found During Migration | Status | Resolution in `v0.1.2` |
| :---: | :--- | :--- | :---: | :--- |
| **5** | `crates/idle-theme-css/styles/*.css`, `crates/idle-theme-dioxus/src/controls_buttons.rs` | Unlayered CSS rules overrode consumer utility specificity, and fixed `height` clipped wrapped button/control labels. | **Resolved in `v0.1.2`** | Wrapped base styles in `@layer idle-theme` and switched controls to `min-height` sizing. |
| **6** | `crates/idle-theme-dioxus/src/{overlay_portal.rs,tooltip.rs,provider.rs}`, `crates/idle-theme-css/styles/overlays.css` | Inline tooltips and InfoTips could clip inside scroll containers or stacking contexts. | **Resolved in `v0.1.2`** | Added root-scoped `ItOverlayContext` and fixed `ItTooltipLayer` (`.it-tooltip-layer`) portal coordination. |
| **7** | `crates/idle-theme-dioxus/src/overlay_geom.rs` | Tooltips/InfoTips near viewport edges lacked automatic flip/clamp positioning. | **Resolved in `v0.1.2`** | Added pure viewport-clamped percentage positioning math with edge flipping and unit tests. |
| **8** | `crates/idle-theme-check/src/contract.rs` | Consumer workspaces unifying `serde_json/preserve_order` (e.g. via `mistralrs-core`) could reorder `ai/manifest.json` keys. | **Resolved in `v0.1.2`** | Added recursive `canonicalize_json_value(Value) -> Value` sorting before pretty-printing in `render_contract_files()` plus regression test. |
| **9** | `crates/idle-theme-check/src/scan/rust_rsx.rs` | `Enum::Variant` and control-flow headers (`match`, `if let`, `::` paths) inside `rsx!` could misparse `:`/`{}` and skip nested elements. | **Resolved in `v0.1.2`** | Added `HeaderMode` tracking, `::` vs `:` discrimination, child tail scanning, and regression tests for `IT003`/`IT005`/`IT006`. |

### 7.2 Cross-App Risk Matrix

| Risk | App(s) | Severity | Mitigation |
| :--- | :--- | :---: | :--- |
| Docker single-context build fails to fetch `idle-theme` or pulls GTK/X11 | `idle-sim-craft` | High | Pin public HTTPS `tag = "v0.1.2"`, bump `Dockerfile` to `rust:1.95-bookworm`, assert `cargo tree --no-default-features --features server` has zero GUI crates. |
| LiveView double CSS injection or `COEP: require-corp` regression | `idle-sim-craft` | High | Serve static bundles via Axum `/assets/*.css`, set `inject_base_css: false` in `liveview_app_root()`, probe headers in `SC-3`, zero external CDNs. |
| Blablalink OAuth popup SDK blocked or flagged by `IT001`/`IT010` | `idle-sim-craft` | Medium | Extract `get_blablalink_auth_popup()` into `src/server_auth_popup.rs` and allowlist only that file for `IT001` & `IT010`. |
| Multi-WebView bounds drift or YouTube Trusted-Types breakage | `idle-sync` | High | Mirror exact `webview_bounds.rs` px values in `--is-*`, use generated `createItIcon(...)` (`createElementNS`, zero `innerHTML`), allowlist `youtube_browse_bridge.js`. |
| `--tray-only` RAM exceeds `<= 18 MiB` or tray colors ignore `VibeTweaks` | `idle-resource` | High | Depend only on `idle-theme-core` (zero UI/WebView deps), fix all 3 `effective_palette()` sites, enforce `cargo xtask soak --duration-secs 60`. |
| `idle-market` `== 19` dep check or `99_COVERAGE_MANIFEST.md` drift | `idle-market` | High | Update BOTH `static_hygiene.rs:522` and `suite_v2_8_b_and_v2_9_a.rs:604` (`19` -> `24`), run full `--dress-rehearsal`, maintain `100%` `git ls-files` manifest parity. |
| Nested `backdrop-filter` (`IT008` / `INV-91`) breaks glass performance | `idle-market` | Medium | Keep `backdrop-filter` strictly on `PLANE2_LEAF_SELECTORS` and keep `floating_glass: false` on `SlideToConfirm` inside `shell/` & `live_unlock_modal/`. |
| Dioxus minor/patch version skew across apps | Apps #1, #3, #4 | Low | Live inspection confirmed all 3 Dioxus apps already resolve `dioxus 0.7.10`, matching `idle-theme-dioxus`. |
| Future AI agents bypass guardrails with bespoke CSS/hex/SVG/emoji | All 4 apps | High | Vendor `ai/AI_UI_CONTRACT.md` + `ai/manifest.json`, embed `[IDLE-THEME PROPOSAL]` rule in `AGENT.md`/`AGENTS.md`, enforce `idle-theme-check` mechanically in `xtask` / `cargo test`. |

### 7.3 Program-Wide Acceptance Criteria & Sign-Off Gates

- [x] **Prerequisite Hygiene:** `idle-theme` `v0.1.1` resolves §7.1 Gaps 1-4 (always green `cargo xtask check`, `builtin` alias, dual-profile panel lockout & per-profile callbacks, exact-path `allow_long_files` for `IT012`), and `v0.1.2` resolves §7.1 #5-9 (`@layer idle-theme` + `min-height`, portal `ItOverlayContext` / `.it-tooltip-layer`, viewport-clamped `overlay_geom.rs`, `preserve_order` JSON canonicalization, and `Enum::Variant` RSX traversal).
- [ ] **Per-App Stage 1 (`compat`) Gate:** Tagged HTTPS git dep pinned (zero committed `[patch]`), `.idle-theme-check.toml` present, `ai/` contract vendored & verified, `AGENT.md`/`AGENTS.md` Stop-and-Propose section added, `ItThemeProvider`/TS bridge + Appearance Settings mounted, app build/tests/clippy green, `idle-theme-check` reports `0 errors`.
- [ ] **Per-App Stage 2 (`strict`) Gate:** `LEGACY_ALIAS_CSS` removed, all `[rules]` warning overrides cleared, `legacy_stage = "strict"`, `idle-theme-check` exits `0` with **`0 errors, 0 warnings`**, all audited icons replaced (`23` + `23` + `29` + `29` = `104` JSON entries), app-specific runtime gates pass (Docker/COEP/anti-flash, Vite dual entry + hibernation diag, `soak <= 18 MiB`, Dress Rehearsal `INV-91`/`INV-192` + `100%` manifest parity).
