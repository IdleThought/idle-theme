# 002 — Studio Desktop Workbench Implementation Plan (`idle-theme` Phase 3)

- **Phase:** Phase 3A -> 3B — Native Dioxus Desktop Workbench (`crates/idle-theme-studio`)
- **Status:** Ready for Peer Review (Plan Only — Implementation Pending Approval)
- **Phase 2 Baseline:** Waves 1–6 passed peer review cleanly (`cargo xtask check`: `10/10 PASS`, `63/63` tests)
- **Public Remote:** `https://github.com/IdleThought/idle-theme.git`
- **Locked Toolchain:** Rust Edition `2024`, Cargo Resolver `3`, MSRV `1.95`, `#![forbid(unsafe_code)]`, zero Node.js/npm, zero external font CDNs (`COEP: require-corp`), UTF-8 (no BOM), LF-only (`\n`), hard line caps from `.idle-theme-check.toml` (`main.rs <= 120`, `lib.rs`/`mod.rs <= 120`, other `.rs <= 400`, `*_tests.rs <= 600`, `.css <= 350`) and `clippy.toml` (`too-many-lines-threshold = 150`, `too-many-arguments-threshold = 8`, `cognitive-complexity-threshold = 30`)
- **Companion Docs:** [001-architecture.md](../spec/001-architecture.md) · [002-tokens-density-guidelines.md](../spec/002-tokens-density-guidelines.md) · [003-component-icon-catalog.md](../spec/003-component-icon-catalog.md) · [001-core-and-guardrails-plan.md](./001-core-and-guardrails-plan.md)

---

## 1. Scope, Carry-Over Polish & Workspace Isolation

### 1.1 In Scope & Non-Goals

- **In Scope (Phase 3B):**
  - Scaffold and implement `crates/idle-theme-studio`, a native Dioxus `0.7.10` Desktop workbench (`dioxus/desktop`, WebView2 on Windows) that 100% dogfoods `idle-theme-dioxus` `It*` primitives and `idle-theme-icons::IconId`.
  - Uncomment `"crates/idle-theme-studio"` in root `Cargo.toml`, reaching the locked 7-member workspace (`core`, `css`, `icons`, `dioxus`, `check`, `studio`, `xtask`).
  - Activate `.run/1_Run_Studio_Release.run.xml` (update `<option name="command" value="run --release -p idle-theme-studio" />` alongside `buildProfileId="release"` and add trailing LF) and `.run/2_Run_Studio_Debug.run.xml` (already sets `RUST_LOG` for `core`/`css`/`dioxus`/`studio`). Note: verify in IntelliJ/RustRover during Wave S1 that passing `--release` in `command` alongside `buildProfileId="release"` does not emit duplicate flags.
  - Bundle the two small Wave 6 carry-over polish fixes into Wave S1 (§1.2).
  - Keep Studio headless-testable via `dioxus-ssr` by splitting `src/lib.rs` (zero `dioxus::desktop` imports) from `src/main.rs` (thin desktop launcher).
- **Non-Goals:**
  - Zero modifications to consuming repos (`idle-market`, `idle-resource`, `idle-sync`, `idle-sim-craft`) — consumer migrations belong to Phase 4.
  - Zero Win32/DWM FFI (`DWMWA_USE_IMMERSIVE_DARK_MODE`, `AppsUseLightTheme`) inside `idle-theme`.
  - Zero Node.js, npm, Tailwind, PostCSS, Sass, `dx` CLI, or external icon packs.
  - Zero external font CDNs or third-party stylesheet URLs (`COEP: require-corp`).
  - Zero silent writes into tracked repo files during normal Studio execution; user preferences and explicit exports write strictly to local app-data storage (§2.2).
  - Zero changes to `crates/idle-theme-css/src/catalog.rs`, `ai/`, or `ts/` unless explicitly approved later.

### 1.2 Wave 6 Carry-Over Polish (Bundled into Wave S1)

| Item | File(s) | Current Behavior | Required Fix in Wave S1 |
| :---: | :--- | :--- | :--- |
| **a** | `.run/7_Export_TS_Bridge.run.xml` | Runs `run -p xtask -- export-ts --out target/ts-bridge` with name `"7. Export: TS Bridge (idle-sync Preview)"`. | Change command to `run -p xtask -- export-ts` so it uses `xtask/src/cli.rs`'s `default_value = "ts"` (writing to tracked `ts/` instead of `target/ts-bridge`), rename to `"7. Export: TS Bridge (idle-sync ts/)"`, and keep trailing LF. |
| **b** | `xtask/src/release.rs`, `xtask/src/xtask_tests.rs` | `print_manual_checklist()` prints step `1.` then jumps straight to `4.`, `5.`, `6.`, `7.` when `current == target` (lines 244–258). | Extract a pure, testable `pub fn format_manual_checklist(current: &str, target: &str, tag: &str) -> Vec<String>` that builds the step list and numbers entries sequentially (`1..=5` when `current == target`, `1..=7` when `current != target`). Add a unit test in `xtask/src/xtask_tests.rs` asserting exact sequential numbering for both branches. |

### 1.3 Workspace Dependency & Feature-Unification Analysis (`dioxus/desktop`)

- **Root `Cargo.toml` invariant:** Keep `[workspace.dependencies].dioxus` strictly headless:
  ```toml
  dioxus = { version = "0.7.10", default-features = false, features = ["macro", "hooks", "html", "signals"] }
  ```
  **NEVER** add `"desktop"` (or `"launch"`) to root `[workspace.dependencies].dioxus`.
- **`crates/idle-theme-studio/Cargo.toml` feature gate:**
  ```toml
  [package]
  name = "idle-theme-studio"
  version.workspace = true
  edition.workspace = true
  rust-version.workspace = true
  repository.workspace = true
  description = "Native Dioxus 0.7.10 desktop workbench for idle-theme"

  [features]
  default = ["desktop"]
  desktop = ["dioxus/desktop"]

  [dependencies]
  dioxus = { workspace = true }
  idle-theme-check = { workspace = true, default-features = false }
  idle-theme-core = { workspace = true, features = ["json"] }
  idle-theme-css = { workspace = true }
  idle-theme-dioxus = { workspace = true }
  idle-theme-icons = { workspace = true, features = ["serde"] }
  serde = { workspace = true }
  serde_json = { workspace = true }

  [dev-dependencies]
  dioxus-ssr = { workspace = true }

  [lints]
  workspace = true
  ```
  > **Wave S1 Verification Note:** Confirm on the first `cargo check -p idle-theme-studio` whether `dioxus::LaunchBuilder::desktop()` in `dioxus 0.7.10` also requires `"dioxus/launch"`. If required, update the feature to `desktop = ["dioxus/desktop", "dioxus/launch"]` inside `crates/idle-theme-studio/Cargo.toml` only.
- **Interaction with per-crate purity (`xtask/src/purity.rs`, Step 9 of `cargo xtask check`):**
  - `cargo tree -p idle-theme-core --edges normal --depth 1 --prefix none` remains strictly `["serde", "thiserror"]` (`json` stays optional, `default = []`).
  - `cargo tree -p idle-theme-icons --edges normal --depth 1 --prefix none` remains strictly `[]`.
  - `cargo tree -p idle-theme-css --edges normal --depth 1 --prefix none` remains strictly `["idle-theme-core"]`.
  - `cargo tree -p idle-theme-dioxus --edges normal --prefix none` remains **100% headless** and free of every crate/prefix in `BANNED_DIOXUS_CRATES` (`dioxus-desktop`, `wry`, `tao`, `gtk`, `gtk-sys`, `gtk3`, `gtk4`, `webkit2gtk`, `webkit2gtk-sys`, `webview2`, `webview2-com`, `webview2-com-sys`, `tokio`, `windows-sys`, `rfd`). Cargo Resolver `3` isolates `idle-theme-studio`'s feature activation from `-p idle-theme-dioxus`, and external consumers (including `idle-sim-craft`'s Linux Docker `--no-default-features --features server` build) never depend on `idle-theme-studio`.
- **Workspace-wide commands (`cargo test --workspace`, `cargo clippy --workspace --all-targets`):**
  - In Steps 2–5 of `cargo xtask check`, Cargo unifies `dioxus/desktop` once across the workspace graph. On Windows, WebView2 (`webview2-com`) builds natively with zero extra SDK setup.
  - Because `src/lib.rs` contains zero `dioxus::desktop` imports and `src/main.rs` gates desktop launch behind `#[cfg(feature = "desktop")]` (printing a clean stderr notice when built with `--no-default-features`), two guarantees hold simultaneously:
    1. All `dioxus-ssr` tests in `idle-theme-dioxus` and `idle-theme-studio` run purely in-memory via `VirtualDom::new(...)` + `dioxus_ssr::render(&dom)` without touching WebView2, `tao`, or `wry`.
    2. Headless Linux environments without GTK/WebKit2GTK can still execute `cargo test -p idle-theme-studio --no-default-features --lib --tests` cleanly.
  - **First-build lockfile note:** Wave S1 performs a one-time online dependency resolution to populate `Cargo.lock` with `dioxus-desktop` and its transitive graph (`wry`, `tao`, `webview2-com`, `tokio`, etc.). Once resolved and locked, `--offline` builds/checks resume cleanly.
- **New Crate Dependency Audit (Minimalism Commitment):**
  - **Zero new third-party crates proposed** beyond activating `dioxus/desktop` (`0.7.10`, already pinned in root `Cargo.toml`).
  - Existing workspace crates reused: `serde`, `serde_json`, `dioxus-ssr` (dev-only), and the 5 internal `idle-theme-*` crates.

| Avoided Crate | Why Excluded | Replacement Used |
| :--- | :--- | :--- |
| `directories` | Extra transitive dep for one JSON path lookup. | `std::env::var_os("LOCALAPPDATA")` (Windows), `XDG_CONFIG_HOME` / `HOME` fallback (Unix) + `std::fs`. |
| `arboard` | Native clipboard FFI crates bloat `Cargo.lock` and Linux headless deps. | `dioxus::document::eval` calling `navigator.clipboard.writeText(...)` (JSON-escaped) under `#[cfg(feature = "desktop")]`, paired with read-only `ItTextarea` fallback in SSR/headless mode (`#![forbid(unsafe_code)]`). |
| `rfd` | Heavy native dialog stack (and explicitly in `BANNED_DIOXUS_CRATES` for headless isolation). | Inline JSON import/export `ItTextarea` + one-click clipboard copy + explicit save to `%LOCALAPPDATA%\idle-theme-studio\exports\<theme-id>.json`. |
| `tracing-subscriber` / direct `tokio` | Dioxus desktop already manages its async event loop; synchronous local config writes are `< 1 ms`. | Synchronous atomic `std::fs` + UI `ItBanner`/`ItToast` notifications + concise `eprintln!` fallback for unrecoverable startup I/O errors. |

### 1.4 Self-Dogfooding, Guardrail Compliance & `catalog.rs` Headroom

- `crates/idle-theme-studio` is built **100%** from `idle-theme-dioxus` `It*` primitives and `idle-theme-icons::IconId`, adds **zero** exemptions to `.idle-theme-check.toml`, and must pass `idle-theme-check` (`IT001`–`IT012`) with **`0 errors, 0 warnings`**.
- **`crates/idle-theme-css/src/catalog.rs` headroom check:** Currently **`381 / 400` lines** (`19` lines remaining before hitting `IT012`).
  - **Decision:** Keep ALL Studio-specific layout rules and Spacing Overlay Inspector (`data-it-inspect="spacing"`) styling inside a private stylesheet `crates/idle-theme-studio/styles/studio.css` (`<= 350` lines, target `~190` lines), injected via `<style id="studio-ui">{STUDIO_CSS}</style>` inside `StudioApp`.
  - **Benefits:**
    1. Zero Studio-only CSS bloat shipped into consuming apps (`idle-market`, `idle-resource`, `idle-sync`, `idle-sim-craft`).
    2. Zero churn to `crates/idle-theme-css/src/catalog.rs` (preserves its `381/400` budget; if Phase 4 ever adds shared library tokens/classes, split `catalog.rs` into `catalog_vars.rs` + `catalog_classes.rs` first).
    3. Keeps all 8 committed `ai/` and `ts/` determinism artifacts byte-for-byte unchanged (`8/8 Match`).
- **Exact `IT001`–`IT012` compliance strategy for Studio `.rs` and `styles/studio.css`:**

| Rule | How `crates/idle-theme-studio` Complies With Zero Exemptions |
| :--- | :--- |
| **`IT001`** (No raw colors) | Zero `#hex`, `rgb()`, `rgba()`, `hsl()`, or standalone `oklch()` literals in `styles/studio.css` or any non-test `.rs` file (including placeholders and default strings). Swatches read `var(--it-*)` or `emit_scoped_theme_css()`; accent pickers reuse `ItColorPicker`; overlay inspector tints use `color-mix(in oklch, var(--it-status-*) ..., transparent)`. |
| **`IT002`** (No raw dimensions) | Every `margin*`, `padding*`, `gap`, `border-radius`, `font-size`, and `z-index` in `studio.css` and inline RSX uses existing `var(--it-*)` tokens (`--it-space-*`, `--it-radius-*`, `--it-text-*`, `--it-z-*`, `--it-card-pad`, `--it-page-gap`) or allowed `0`/`1px`/`50%`/`100%`. Spacing ruler bars use `width: var(--it-space-N)`. |
| **`IT003`** (No raw inline UI `<svg>`) | Zero inline UI `<svg>` tags. Demo chart inside `ItChartFrame` sets `"data-it-chart": "true"` and reuses `.it-preview-chart-line` / `.it-preview-chart-area`. Icon Browser's ARIA preview calls `icon.render_svg(size, label)` at runtime (no literal `"<svg"` markup in source). |
| **`IT004`** (No banned Unicode UI glyphs) | Zero banned emojis or Unicode symbols in `.rs` strings; use ASCII (`1360x860`, `-`) and `<ItIcon />`. |
| **`IT005`** (Single-Tooltip) | Zero native `title:` attributes anywhere; use `ItInfoTip`, `ItTooltip`, and `aria_label`. |
| **`IT006`** (Button Parity) | Zero raw `button {}` elements in Studio RSX; compose `ItButton`, `ItIconButton`, `ItSegmented`, `ItTabBar`, `ItNavItem`, `ItSwitch`, and `ItRadioCard`. |
| **`IT007`** (Approved classes & vars) | `check_markup_classes` (`crates/idle-theme-check/src/rules/tokens_checks.rs`) validates only `it-*` classes, and `check_var_ref` validates `var(--*)`. Private Studio rules use `.studio-*` class names and reference **only** existing `DEFINED_IT_VARS` (zero new `--it-*` or `--studio-*` custom properties). |
| **`IT008`** (No nested blur) | Zero `backdrop-filter` declarations inside `styles/studio.css`; Plane 2 leaf blur comes exclusively from `idle-theme-css`. |
| **`IT009`** (No legacy vars) | Zero unprefixed `--bg-*`, `--text-*`, `--space-*`, etc. references. |
| **`IT010`** (COEP & local paths) | Zero external URLs, zero CDN references, zero local absolute filesystem paths. |
| **`IT011`** (Safety & hygiene) | `#![forbid(unsafe_code)]`, zero non-test `.unwrap()`/`.expect()`/`panic!()`, UTF-8 (no BOM), LF-only (`\n`). `src/lib.rs` sets `#![allow(missing_debug_implementations)]` (matching `idle-theme-dioxus/src/lib.rs` for Dioxus `#[component]`/`Props` macro outputs while all hand-authored public types explicitly derive `Debug`). |
| **`IT012`** (File-size caps) | `main.rs <= 120`, `lib.rs` and `views/mod.rs <= 120`, all other `.rs <= 400`, `tests/*_tests.rs <= 600`, `styles/studio.css <= 350`. |

### 1.5 `IconId::Sliders` Resolution

- **Verified ground truth:** `crates/idle-theme-icons/src/id.rs` defines exactly **71** `IconId` variants across **36** semantic groups (`21` Nav, `21` Actions, `18` Domain, `11` Lab) and does **not** include a `Sliders` variant. `docs/spec/003-component-icon-catalog.md` §4.1 already notes `Sliders / Settings` for View 2.
- **Decision:** **Reuse existing `IconId::Settings` for View 2 (`Theme Editor`).**
  - Gives all 7 sidebar views 7 distinct canonical icons: `LayoutGrid` (Overview & Tokens), `Settings` (Theme Editor), `Layers` (Component Gallery), `Search` (Icon Browser), `PanelLeft` (Density & Layout Lab), `Home` (Settings Panel Preview), `ShieldCheck` (Guardrail Contract Inspector).
  - Preserves the locked `71 icons / 36 groups` contract with zero churn across `idle-theme-icons`, `ai/manifest.json`, `ai/AI_UI_CONTRACT.md`, and `ts/icons.ts`.

---

## 2. Desktop Shell, Boot Polish & Persistence Design

### 2.1 Native Window Setup & Zero-Flash Boot (`src/main.rs <= 120` lines)

1. Load `StudioPersistedState` synchronously from local app-data storage (§2.2) **before** creating the desktop window; fall back to defaults cleanly if missing or corrupt (queuing a non-blocking warning toast for corrupt recovery).
2. Resolve the initial `ResolvedTheme` via `idle_theme_core::resolve_theme(&state.config, &registry, defaults, state.os_prefers_dark_sim)`.
3. Configure `dioxus::desktop::Config` / `WindowBuilder`:
   - Window title: `"Idle Theme Studio"`
   - Default logical inner size: `1360x860` (`LogicalSize::new(1360.0, 860.0)`)
   - Minimum logical inner size: `960x640` (`LogicalSize::new(960.0, 640.0)`)
   - Resizable: `true`, native menu bar disabled (`with_menu(None)`)
   - **Pre-mount background color:** pass `resolved.canvas_rgba_tuple()` (derived directly from `idle_theme_core::ResolvedTheme::canvas_rgba()`) to `.with_background_color(...)`.
   - **Frame-0 HTML head guard:** pass `.with_custom_head(...)` injecting a tiny inline `<style>html, body { margin: 0; background: <canvas_hex>; color-scheme: <dark|light>; }</style>` so WebView2 renders the exact active canvas color on the very first painted frame with zero white or dark flash regardless of whether the saved theme is Dark or Light.
4. Inject `initial_state` via `LaunchBuilder::desktop().with_cfg(cfg).with_context(initial_state).launch(StudioApp)`. Inside `StudioApp`, read initial state via `try_use_context::<StudioPersistedState>().unwrap_or_default()` so headless `dioxus-ssr` tests mount `StudioApp` without desktop context.

### 2.2 Local App-Data Persistence (`src/persistence.rs <= 220` lines)

- **Storage path resolution (pure `std::env`):**
  - Windows: `%LOCALAPPDATA%\idle-theme-studio\studio_state.json`
  - Unix / XDG: `$XDG_CONFIG_HOME/idle-theme-studio/studio_state.json`, falling back to `$HOME/.config/idle-theme-studio/studio_state.json`
  - Graceful fallback: if neither env var exists, operate in memory-only mode with a subtle footer indicator (`"Session only"`).
- **Schema (`StudioPersistedState`, `schema_version = 1`, serialized with `idle-theme-core` `json` feature / `serde_json`):**
  - `schema_version: u32` (must be `1`)
  - `active_view: StudioView`
  - `sidebar_collapsed: bool`
  - `config: ThemeConfig`
  - `custom_themes: Vec<ThemeDefinition>`
  - `simulated_app: SimulatedAppProfile` (`IdleMarket`, `IdleResource`, `IdleSync`, `IdleSimCraft`)
  - `dual_profile: ItDualProfileState`
  - `inspect_spacing: bool`
  - `simulate_reduced_motion: bool`
  - `simulate_reduced_transparency: bool`
  - `os_prefers_dark_sim: bool`
- **Atomic write & corrupt recovery:**
  - Writes go to `studio_state.json.tmp`, call `File::sync_all()`, and atomically replace `studio_state.json` via `std::fs::rename` (creating parent dir on demand).
  - If an existing `studio_state.json` fails JSON parsing or has an unknown `schema_version`, preserve it by renaming to `studio_state.json.corrupt` (best-effort), return `StudioPersistedState::default()`, and emit a warning `ItToast` so zero data is silently lost and startup never panics.
- **Explicit export directory:** User-triggered `"Save Export to AppData"` writes solely to `<studio_data_dir>/exports/<theme-id>.json` (validated via `validate_theme_id`). Studio **never** writes into the tracked repository tree.
- **Test safety flag:** `persist_enabled: bool` (`true` in desktop `main.rs`, `false` in headless SSR tests) guarantees automated tests never read or modify a developer's `%LOCALAPPDATA%`.

### 2.3 Safe Clipboard Copy & Export Snippets (`src/clipboard.rs`, `src/export_snippets.rs`)

- **`clipboard.rs`:**
  - `pub fn copy_text_to_clipboard(text: &str) -> ClipboardResult`:
    - Under `#[cfg(feature = "desktop")]`, JSON-escapes `text` via `serde_json::to_string(text)` (preventing script injection) and triggers `dioxus::document::eval("navigator.clipboard?.writeText(<escaped>)")`.
    - Under `#[cfg(not(feature = "desktop"))]` or headless SSR tests, returns `ClipboardResult::FallbackInline` cleanly without panicking.
  - Every copy button updates its label/icon (`IconId::Copy` -> `IconId::Check`) and pushes a dismissible `ItToast` confirmation. Export views also expose a selectable read-only `ItTextarea` fallback.
- **`export_snippets.rs`:**
  - `format_rust_palette_const(def: &ThemeDefinition) -> String`: emits a ready-to-paste `pub const <UPPER_SNAKE_ID>: ThemeDefinition = ...` literal matching `palettes_dark.rs`/`palettes_light.rs` conventions (`ThemeId::from_static(...)`, `HexColor::from_hex_u32(0xrrggbb)`).
  - `format_icon_rust(id: IconId) -> String`: `IconId::<Variant>`
  - `format_icon_ts(id: IconId, size: IconSize) -> String`: `createItIcon('<slug>', <px>)`
  - `format_css_var_ref(var: &str) -> String`: `var(--it-...)`
  - `format_proposal_template(app_id: &str) -> String`: returns the exact verbatim `[IDLE-THEME PROPOSAL]` markdown block from `ai/AI_UI_CONTRACT.md`.

### 2.4 Global Workbench Shell & Live Toolbar (`src/app.rs`, `src/chrome.rs`)

- **Root provider wiring (`src/app.rs`):**
  - Renders `ItThemeProvider` wired to live `config`, `registry`, `defaults`, `os_prefers_dark`, `series_namespace`, `theme_label_overrides`, `reduced_motion`, `reduced_transparency`, and `debug_spacing: state.inspect_spacing`.
  - Injects `<style id="studio-ui">{STUDIO_CSS}</style>` inside `.studio-workspace`, carrying `"data-it-inspect": state.inspect_spacing.then_some("spacing")`.
- **`ItAppShell` regions (`src/chrome.rs`):**
  - **`ItTopBar` (`sticky: true`):**
    - `start`: Studio title (`Idle Theme Studio`), active view pill, and live WCAG headline `ItBadge` (`AAA` / `AA` / `LOW` + `.it-num` min ratio).
    - `center`: Quick theme `ItSelect` (all 16 built-in + custom themes), quick Dark/Light `ItIconButton` (`IconId::Sun` / `IconId::Moon`), Density `ItSegmented` (`Comfortable` | `Compact`), Glass `ItSegmented` (`Liquid` | `Subtle` | `Crisp`).
    - `end`: `"Inspect"` toggle `ItButton` (`IconId::Crosshair`, `pressed: Some(inspect_spacing)`), Accessibility simulator trigger (`ItPopover` housing `reduced_motion` and `reduced_transparency` `ItSwitch` toggles).
  - **Collapsible `ItSidebar`:** 2 `ItNavGroup`s covering all 7 views (`Overview & Tokens`, `Theme Editor`, `Component Gallery`, `Icon Browser` [badge `71`], `Density & Layout Lab` / `Settings Panel Preview`, `Guardrail Contract Inspector` [badge `12`]). Collapse toggle persists across sessions.
  - **`ItStatusFooter`:** Active theme ID + polarity + glass/density summary (`start`), persistence status (`"Saved locally"` / `"Session only"`) (`center`), and catalog counts (`16 themes | 11 swatches | 71 icons | 167 vars | 175 classes`) (`end`).
  - **Global `ItToastStack`:** Displays transient copy, save, import, export, and corrupt-recovery notifications with dismiss buttons.

---

## 3. Detailed Design of All 7 Interactive Studio Views

Every view reads live `StudioState` and `use_it_theme()` so changes in the global toolbar or `Theme Editor` reflect instantaneously across the entire workbench.

### 3.1 View 1 — Overview & Tokens (`views/overview_tokens.rs`, `views/overview_tokens_sections.rs`)

- **Purpose:** Interactive living reference for every canonical `--it-*` token, scale, and glass/elevation layer.
- **Layout & State:** Local `search_query: Signal<String>` and `active_section: Signal<TokenSectionTab>` (`All`, `Palette`, `Typography`, `Spacing`, `Radii`, `Elevation`, `Z-Index`).
- **Composed Primitives & Sections:**
  1. Summary strip of 4 `ItKpiTile`s (`Themes: 16`, `Swatches: 11`, `Defined Vars: 167`, `Classes: 175`) with `.it-num`.
  2. Filter toolbar: `ItSearchInput` + `ItTabBar` (`ItTabVariant::Pill`).
  3. **Palette Grid:** All **20** semantic + series slots (`bg_canvas`, `bg_surface`, `bg_elevated`, `border_default`, `text_primary`, `text_secondary`, `text_muted`, `accent_primary`, `accent_secondary`, `status_safe`, `status_warn`, `status_danger`, `series_1..8`) rendered as `.studio-swatch-card`s inside `ItCard`, each showing live `var(--it-*)` color preview, `.it-num` hex value, computed live WCAG ratio + `ItBadge` against `bg_surface` (and `accent_ink` on solid accent), and one-click `ItIconButton` (`IconId::Copy`) copying `var(--it-...)`. Secondary disclosure lists derived tokens (`--it-bg-inset..scrim`, `--it-accent-soft/hover/border`, `--it-status-*-soft/ink`, `--it-focus-ring`).
  4. **Typography Scale Specimen:** Renders `--it-font-sans` and `--it-font-mono` specimens for all 7 sizes (`--it-text-xs` through `--it-text-2xl`) and weights (`400`–`700`), plus a side-by-side `.it-num` tabular numeral alignment comparison.
  5. **Material 4px/8px Spacing Ruler:** Visual bars for `--it-space-0`, `1` (`4px`), `2` (`8px`), `3` (`12px`), `4` (`16px`), `5` (`20px`), `6` (`24px`), `8` (`32px`) where bar widths bind directly to `width: var(--it-space-N)` (zero raw `px` literals) alongside copy buttons.
  6. **Border Radii Specimen:** Live preview boxes for `--it-radius-xs`, `sm`, `md`, `lg`, and `pill` reacting immediately to global `Sharp` / `Modern` / `Soft` selection.
  7. **Elevation & 3-Plane Glass Cards:** Side-by-side demonstration of Plane 0 (canvas + ambient glow), Plane 1 (`.it-card` opaque/tinted, zero blur), and Plane 2 (floating `.it-popover` leaf blur note), plus shadow tiers (`none`, `card`, `popover`, `modal`).
  8. **Z-Index Layer Map:** Ordered `ItDataTable` / stacked visual strips covering all 11 canonical tiers (`--it-z-leaf: -1` through `--it-z-shutdown: 200`).

### 3.2 View 2 — Theme Editor (`views/theme_editor.rs`, `views/theme_editor_export.rs`)

- **Purpose:** Live 20-slot palette authoring, contrast hardening, swatch/polarity testing, and direct promotion back to `idle-theme-core`.
- **Layout & State:** Uses `ItSplitPane` (`ItSplitLayout::AsideRight`). Local signals: `selected_theme_id`, `import_draft`, `export_mode` (`Json` | `Rust`), `confirm_delete: bool`, `hex_errors: BTreeMap<&'static str, String>`, `editor_banner: Option<ItSettingsBanner>`.
- **Left Editor Column:**
  - Action toolbar (`ItButtonGroup`): theme selector `ItSelect`, `"Duplicate as Custom"` (`IconId::Copy`), `"Reset Custom Edits"`, `"Import JSON"` (`IconId::Upload`), `"Export / Promote"` (`IconId::Download`), and 2-step inline `"Delete Custom"` (`IconId::Trash`, disabled on built-ins).
  - Built-in protection `ItBanner` (`Info`): built-in themes stay read-only until duplicated as custom (never mutate `BUILTIN_THEMES`).
  - Metadata row (custom themes): display name `ItInput`, polarity `ItSegmented` (`Dark` | `Light`), validated `ThemeId` `ItBadge`.
  - **Polarity & 11-Swatch Accent Tester:** Hosts `ItColorPicker` showing all 11 polarity-aware swatches (explicitly including `mint-frost` and `lime-spark`), custom hex override input, and live 2-part `AccentContrastMeter` readout (`Surface vs Accent`, `Ink vs Accent`).
  - **20-Slot Editor (5 `ItDisclosure` groups):** `Surfaces (4)`, `Text (3)`, `Accents (2)`, `Status (3)`, `Chart Series (8)` (labels honor active `SeriesNamespace`). Each slot row displays semantic label + slot key, live `<input type="color">`, validated hex `ItInput`, and an instant WCAG grade `ItBadge` (`AAA`/`AA`/`AA-LG`/`FAIL`) updated on every keystroke (`< 0.1 ms` pure-Rust math).
- **Right Live Preview & Export Column:**
  - **Scoped Preview Card:** Renders `.studio-editor-preview` styled via `emit_scoped_theme_css(&preview_resolved, ".studio-editor-preview")` with a mini shell header, KPI `.it-num`, primary/danger `ItButton`s, `ItBadge`s, and a 4-series demo chart (`data-it-chart="true"`).
  - **Full 13-Pair WCAG 2.1 Matrix:** `ItDataTable` listing every pair from `evaluate_palette_wcag(&edited.palette)` with `.it-num` ratio and `ItBadge` grade, topped by a danger/warn `ItBanner` if any pair drops below `4.5:1`.
  - **Import / Export / Promote Panel:** Toggleable `ItTextarea` supporting JSON import (including legacy market/telemetry series aliases), `"Export Theme JSON"` (copy + read-only JSON), `"Copy Rust Palette Snippet"` (`format_rust_palette_const()`), and `"Save Export to AppData"` (writes to `<studio_data_dir>/exports/<id>.json`).

### 3.3 View 3 — Component Gallery (`views/component_gallery.rs`, `views/component_gallery_ext.rs`)

- **Purpose:** Interactive catalog of every canonical `It*` primitive across all 5 categories with live state manipulation and real overlay triggers.
- **Layout & State:** Top `ItTabBar` (`All`, `App Shell`, `Containers`, `Actions & Controls`, `Data & Media`, `Feedback & Overlays`) + live State Control Bar (`ItCard`):
  - `disabled: bool` (`ItSwitch`), `loading: bool` (`ItSwitch`), `error: bool` (`ItSwitch`), `show_icons: bool` (`ItSwitch`), `btn_size: ItButtonSize` (`Default` | `Sm` `ItSegmented`), `btn_variant: ItButtonVariant` (`ItSelect`), `modal_size: ItModalSize` (`Sm`/`Md`/`Lg`/`Xl`), `drawer_mode: ItDrawerMode` (`Push`/`Overlay`), `drawer_side: ItDrawerSide` (`Right`/`Left`).
  - Live overlay state signals: `modal_open`, `drawer_open`, `popover_open`, `infotip_open`, `slide_confirmed`.
- **Category Coverage:**
  1. **App Shell:** Embedded mini demos of `ItTopBar`, `ItSidebar` (`ItNavGroup`/`ItNavItem`), `ItStatusFooter`, `ItContextualStrip` (all 5 variants), `ItSplitPane`, and `ItSettingsShell` (compact preview frame).
  2. **Containers:** `ItCard` (all 5 variants), `ItPanel`, `ItKpiTile` (all 5 variants + `info_tip`), `ItDisclosure` (3 variants), `ItTabBar` (`Underline`/`Pill`/`Rail`).
  3. **Actions & Controls:** `ItButton` (all 6 variants honoring `disabled`/`loading`/`size`/`show_icons`), `ItIconButton` (all 3 variants + `ItTooltip`), `ItButtonGroup`, `ItSegmented`, `ItSwitch`, `ItCheckbox` (unchecked/checked/indeterminate), `ItRadioGroup` + `ItRadioCard`, `ItInput` / `ItSearchInput` / `ItTextarea` (wired to live `error` toggle), `ItSelect`, `ItSlider`, `ItSlideToConfirm`, and `ItColorPicker`.
  4. **Data & Media:** `ItDataTable` (interactive sorting via `aria-sort` + expandable child rows + `.it-num`), `ItList`/`ItListRow`, `ItKeyValueStrip`, `ItBadge` (all 7 tones + dot/icon/pulse), `ItStatusDot`, `ItProgressBar` (`Sm`/`Md`/`Lg` + multi-segment), `ItChartFrame` (with `data-it-chart="true"` 4-series demo chart + legend + hover readout), `ItMediaFrame` (`Crisp` zero-blur container), and `ItLogConsole` (live/paused filterable rows).
  5. **Feedback & Overlays:** Live trigger buttons opening real `ItModal` (`Sm`/`Md`/`Lg`/`Xl`), `ItDrawer` (`Push`/`Overlay`, `Left`/`Right`), `ItPopover`, `ItInfoTip`, `ItTooltip`, and pushing dismissible notifications (`Info`/`Safe`/`Warn`/`Danger`) into the global `ItToastStack`, alongside `ItBanner` (4 tones), `ItEmptyState`, `ItErrorState`, `ItSpinner` (`Sm`/`Md`/`Lg`), and `ItSkeleton` (`Line`/`Title`/`Block`/`Circle`).

### 3.4 View 4 — Icon Browser (`views/icon_browser.rs`)

- **Purpose:** Searchable, group-filterable inspector across all **71** `IconId` variants and all **36** semantic groups from `003-component-icon-catalog.md`.
- **Layout & State:** Local `query: Signal<String>`, `category: Signal<Option<IconCategory>>`, `group_filter: Signal<Option<IconGroup>>`, `preview_size: Signal<IconSize>` (default `Md`), `preview_kind: Signal<ThemeKind>` (light/dark tile backdrop tester), `selected: Signal<IconId>`, `aria_mode_labeled: Signal<bool>`, `custom_aria_label: Signal<String>`.
- **Controls & Grid:**
  - `ItSearchInput` matching slug, Rust variant name, group name, and `aria_hint`.
  - `IconCategory` `ItSegmented` (`All` | `Nav (21)` | `Actions (21)` | `Domain (18)` | `Lab (11)`).
  - `IconGroup` `ItSelect` spanning all **36** groups (`IconGroup::ALL`), including explicit info banners when inspecting **Group 33 (`status_presence_dot`)** (renders live `.it-dot` swatches, explaining CSS-not-SVG disposition) or **Group 36 (`app_branding_tray`)** (explaining app-owned brand asset boundary).
  - Optical size `ItSegmented` (`14px` `Xs` | `16px` `Sm` | `20px` `Md` | `24px` `Lg`) + backdrop polarity toggle.
  - Responsive `.studio-icon-grid` rendering matching `IconId`s via `<ItIcon />` inside selectable `.studio-icon-tile` cards (`ItEmptyState` when zero icons match).
- **Selected Icon Inspector (`ItCard` aside):**
  - Displays all 4 optical sizes (`14px`, `16px`, `20px`, `24px`) side-by-side on the chosen light/dark backdrop.
  - **Decorative vs Labeled ARIA Inspector:** `ItSwitch` toggling between decorative (`aria-hidden="true" focusable="false"`) and meaningful labeled (`role="img" aria-label="..."`) modes, showing the exact live output of `selected.render_svg(preview_size, aria_label)` in a read-only `ItTextarea` (proving zero `<title>` or `title=` attributes).
  - **3 one-click copy buttons:** Rust (`IconId::<Variant>`), kebab-case slug (`<slug>`), and TypeScript (`createItIcon('<slug>', <px>)`).

### 3.5 View 5 — Density & Layout Lab (`views/density_lab.rs`, `views/density_lab_panes.rs`)

- **Purpose:** Side-by-side spatial comparison of `Comfortable` vs `Compact` and `Liquid` vs `Crisp`, plus the interactive **Spacing & Padding Overlay Inspector**.
- **Layout & Controls:**
  - Top toolbar (`ItCard`):
    - **Spacing & Padding Overlay Inspector** `ItSwitch` (`data-it-inspect="spacing"`, synced directly with the global TopBar `"Inspect"` toggle).
    - Glass comparison `ItSegmented` (`Follow Global` | `Liquid` | `Crisp` | `Left Liquid / Right Crisp`).
    - Color-coded legend (`ItBadge`s): `Margin` (`--it-status-warn`), `Padding` (`--it-status-safe`), `Gap` (`--it-accent-secondary`), `Hit Target Height` (`--it-accent-primary`).
  - **Numeric Token Comparison Table (`ItDataTable`):** Side-by-side `Comfortable` vs `Compact` specs (`--it-control-h` `34px`/`28px`, `--it-control-h-sm` `28px`/`24px`, `--it-topbar-h` `52px`/`44px`, `--it-sidebar-w` `216px`/`188px`, `--it-card-pad` `16px`/`12px`, `--it-page-gap` `16px`/`12px`, `--it-table-row-h` `38px`/`30px`).
  - **Side-by-Side Split View (`ItSplitPane::Equal` using `ItDensityZone`):**
    - **Left Pane (`Density::Comfortable` — Full Dashboard Chrome):** Framed mini app shell (`ItTopBar` 52px, collapsible `ItSidebar` 216px, 3 `ItKpiTile`s with `.it-num`, height-parity toolbar pairing `ItSearchInput` + `ItButton` + `ItIconButton` at `34px`, `ItCard` with `ItDataTable` 38px rows, `ItStatusFooter` 28px).
    - **Right Pane (`Density::Compact` + `data-it-glass="crisp"` — Low-Chrome `idle-sync`-Style Media Header):** Compact `44px` `ItTopBar`, `36px` `ItContextualStrip`, zero-blur `ItMediaFrame` viewport placeholder, toggleable push `ItDrawer` containing a compact `ItList` with `IconId::GripVertical` reorder hints and `24px` `Sm` `ItIconButton`s.
- **How `data-it-inspect="spacing"` Works (Zero `IT001`/`IT002`/`IT007` Violations):**
  - When toggled on, `studio.css` activates `[data-it-inspect="spacing"]` rules scoped inside `.studio-workspace`:
    - Margins highlighted with dashed `outline: 1px dashed color-mix(in oklch, var(--it-status-warn) 78%, transparent);` on section/card wrappers.
    - Paddings highlighted with inset `box-shadow: inset 0 0 0 var(--it-space-1) color-mix(in oklch, var(--it-status-safe) 28%, transparent);` on `.it-card`, `.it-topbar`, `.it-sidebar`, `.it-modal`, and `.it-table td`.
    - Gaps highlighted with `outline: 1px dashed color-mix(in oklch, var(--it-accent-secondary) 75%, transparent);` on `.it-btn-group`, `.it-split-pane`, and `.it-preview-grid`.
    - Hit-target heights highlighted on `.it-btn`, `.it-icon-btn`, `.it-input`, and `.it-select`.
  - Companion `.studio-inspect-chip` badges (rendered only when `inspect_spacing == true`, zero DOM overhead when off) annotate live density values (`pad: 16px --it-card-pad`, `h: 34px --it-control-h`, `topbar: 52px --it-topbar-h` vs `pad: 12px`, `h: 28px`, `topbar: 44px`, `h-sm: 24px --it-control-h-sm`).

### 3.6 View 6 — Settings Panel Preview (`views/settings_preview.rs`)

- **Purpose:** Verify the real drop-in `ItAppearanceSettingsPanel` under all 4 consuming application profiles before Phase 4 migration.
- **Simulated App Profile Switcher (`SimulatedAppProfile`):**

| Profile | `AppThemeDefaults` Constant | Glass Default | Glow Default | Dual Profile | Default Swatch | `SeriesNamespace` | Label Override Check |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **`idle-market`** | `IDLE_MARKET_DEFAULTS` | `Liquid` | `Subtle` | **`true`** (`Standard` / `KIT (31d)`) | `None` | `Market` (`Price..Signal`) | `kit-violet-dark` -> `"KIT Violet (31d Compliance)"`, `kit-violet-light` -> `"KIT Violet Daylight"` |
| **`idle-resource`** | `IDLE_RESOURCE_DEFAULTS` | `Crisp` | `Off` | `false` | `None` | `Telemetry` (`CPU..Pinned`) | Canonical (`Royal Violet`) |
| **`idle-sync`** | `IDLE_SYNC_DEFAULTS` | `Crisp` | `Subtle` | `false` | `None` (supports `lime-spark`) | `None` (`Series 1..8`) | Canonical (`Royal Violet`) |
| **`idle-sim-craft`** | `IDLE_SIM_CRAFT_DEFAULTS` | `Crisp` | `Off` | `false` | **`Some(CyanPulse)`** | `None` (`Series 1..8`) | Canonical (`Royal Violet`) |

- **Controls & Live Panel:**
  - `ItSegmented` app selector + `"Apply App Defaults"` `ItButton` (resets live preview `config` to `ThemeConfig::default_for(profile.defaults())`) + simulated OS Dark/Light `ItSwitch` (`Follow Windows` tester).
  - `ItKeyValueStrip` summarizing the active profile's exact defaults and `SeriesNamespace`.
  - Hosts the **real** `ItAppearanceSettingsPanel` directly wired to Studio's live `config`, `registry`, `dual_profile`, `on_change`, `on_save_custom`, `on_delete_custom`, `on_reset_defaults`, `on_select_profile`, and `on_swap_profiles` handlers so edits flow seamlessly between Views 1, 2, 5, and 6.

### 3.7 View 7 — Guardrail Contract Inspector (`views/contract_inspector.rs`)

- **Purpose:** Live read-only audit dashboard powered directly by `idle-theme-check` (`default-features = false`, zero duplicate hardcoding).
- **Live Data Source:** Calls `idle_theme_check::render_contract_files()`, `verify_all_builtin_wcag()`, `sha256_hex()`, `canonical_components()`, and `LintRuleId::ALL` in-process (cached once via `use_memo`).
- **Top KPI Strip (`ItKpiTile`):**
  - `Themes: 16`, `Swatches: 11`, `Icons / Groups: 71 / 36`, `Vars / Classes: 167 / 175`, plus live `WCAG Matrix` `ItBadge` (`PASS`, `16x11, 0 failures`).
- **4 Sub-Tabs (`ItTabBar`):**
  1. **Lint Rules (`IT001`–`IT012`):** `ItDataTable` displaying code (`IT001`–`IT012`), slug, default severity (`ItBadge`: `Error` / `Warn→Error`), concise mechanical description, and allowlist escape hatch.
  2. **Allowlisted Domain Namespaces:** 4 `ItCard`s parsed directly from live `manifest.json["allowlisted_domain_namespaces"]` covering `idle-market`, `idle-resource`, `idle-sim-craft` (highlighting `--status-cliff`), and `idle-sync`.
  3. **Stop-and-Propose Template:** Formatted preview of the verbatim `[IDLE-THEME PROPOSAL]` block extracted from `AI_UI_CONTRACT.md` with an app selector and one-click `"Copy Proposal Template"` `ItButton` (plus selectable read-only `ItTextarea`).
  4. **Raw Artifacts:** Switchable read-only `ItTextarea` showing live `ai/AI_UI_CONTRACT.md` and `ai/manifest.json` alongside their computed `sha256_hex` checksums and copy buttons.

---

## 4. File Tree, Module Budgets & Wave Breakdown (S1–S4)

### 4.1 Planned File Tree (`crates/idle-theme-studio/**`)

```text
crates/idle-theme-studio/
├── Cargo.toml                            # default = ["desktop"]; desktop = ["dioxus/desktop"]
├── styles/
│   └── studio.css                        # <= 350 lines (target ~190): .studio-* layouts + data-it-inspect="spacing"
├── src/
│   ├── main.rs                           # <= 120 lines (target ~75): load state, WindowBuilder, canvas_rgba, launch
│   ├── lib.rs                            # <= 120 lines (target ~60): #![forbid(unsafe_code)], public exports, StudioApp
│   ├── app.rs                            # <= 280 lines: StudioApp root, ItThemeProvider, style injection, routing
│   ├── chrome.rs                         # <= 320 lines: ItTopBar, ItSidebar (7 views), ItStatusFooter, ItToastStack
│   ├── state.rs                          # <= 340 lines: StudioState, StudioView, SimulatedAppProfile, ToastItem, helpers
│   ├── persistence.rs                    # <= 220 lines: StudioPersistedState, OS data path, atomic write, corrupt recovery
│   ├── clipboard.rs                      # <= 120 lines: safe document::eval clipboard helper + SSR fallback
│   ├── export_snippets.rs                # <= 240 lines: Rust palette const, IconId/TS, CSS var, proposal snippet formatters
│   └── views/
│       ├── mod.rs                        # <= 120 lines (target ~35): view module exports + dispatch helper
│       ├── overview_tokens.rs            # <= 360 lines: View 1 palette grid, KPI strip, search/tab filtering
│       ├── overview_tokens_sections.rs   # <= 340 lines: View 1 typography, spacing ruler, radii, glass, z-index
│       ├── theme_editor.rs               # <= 380 lines: View 2 toolbar, accent tester, 20-slot editor, live preview
│       ├── theme_editor_export.rs        # <= 300 lines: View 2 13-pair WCAG table, JSON import/export, Rust/AppData save
│       ├── component_gallery.rs          # <= 380 lines: View 3 state bar + Shell, Containers, Controls showcases
│       ├── component_gallery_ext.rs      # <= 360 lines: View 3 Data/Media, Feedback/Overlays + live modal/drawer/toast
│       ├── icon_browser.rs               # <= 380 lines: View 4 71-icon/36-group search, size switcher, ARIA inspector
│       ├── density_lab.rs                # <= 320 lines: View 5 inspector toggle, legend, glass compare, numeric table
│       ├── density_lab_panes.rs          # <= 340 lines: View 5 Comfortable dashboard vs Compact media split panes
│       ├── settings_preview.rs           # <= 280 lines: View 6 4-app simulator + live ItAppearanceSettingsPanel
│       └── contract_inspector.rs         # <= 360 lines: View 7 live manifest KPIs, IT001-IT012, namespaces, proposal
└── tests/
    ├── studio_state_tests.rs             # <= 450 lines: persistence round-trip, corrupt recovery, export snippets, state
    ├── studio_views_a_tests.rs           # <= 550 lines: SSR tests for Shell + Views 1, 2, 4
    └── studio_views_b_tests.rs           # <= 550 lines: SSR tests for Views 3, 5, 6, 7 + cross-view contract checks
```

> **Line-Cap Headroom:** Every `.rs` file stays comfortably under `400` lines (`main.rs`, `lib.rs`, `views/mod.rs` under `120`), every `tests/*_tests.rs` file stays under `600` lines, and `styles/studio.css` stays under `350` lines.

### 4.2 Wave Breakdown (S1–S4)

Each wave ends at a green `cargo xtask check` gate and is independently peer-reviewable before starting the next wave.

| Wave | Deliverables | Files Touched / Created | Tests Added | Gate Criteria |
| :---: | :--- | :--- | :--- | :--- |
| **Wave S1**<br>Carry-over + Shell | 1. Fix `.run/7_Export_TS_Bridge.run.xml` (`export-ts` -> `ts/`).<br>2. Fix `xtask/src/release.rs` sequential checklist numbering when `current == target`.<br>3. Uncomment `"crates/idle-theme-studio"` in root `Cargo.toml`; update `.run/1_Run_Studio_Release.run.xml`.<br>4. Scaffold `idle-theme-studio` (`Cargo.toml`, `studio.css`, `main.rs`, `lib.rs`, `state.rs`, `persistence.rs`, `clipboard.rs`, `export_snippets.rs`, `app.rs`, `chrome.rs`, `views/mod.rs` with 7 clean placeholder cards). | `.run/7`, `.run/1`, `Cargo.toml`, `Cargo.lock`, `xtask/src/release.rs`, `xtask/src/xtask_tests.rs`, `crates/idle-theme-studio/{Cargo.toml,styles/studio.css,src/*.rs,src/views/mod.rs}` | `xtask`: sequential checklist test (`current == target` & `current != target`).<br>`studio_state_tests.rs`: atomic save/load, corrupt recovery, path helper, snippet formatter, default state. | `cargo check -p idle-theme-studio` (verify `dioxus/desktop` vs `launch` flag), `cargo test -p idle-theme-studio --no-default-features --lib --tests`, `cargo xtask check` (`10/10 PASS`, purity verified). |
| **Wave S2**<br>Views 1, 2 & 4 | Implement **Overview & Tokens**, **Theme Editor** (incl. 13-pair WCAG matrix, JSON import/export, Rust snippet, AppData save), and **Icon Browser** (all 71 icons, 36 groups, 4 sizes, ARIA inspector, 3 copy buttons). | `views/overview_tokens.rs`, `views/overview_tokens_sections.rs`, `views/theme_editor.rs`, `views/theme_editor_export.rs`, `views/icon_browser.rs`, `views/mod.rs` | `studio_views_a_tests.rs`: headless `dioxus-ssr` render + contract assertions for shell and Views 1, 2, 4 (all 20 palette slots, spacing vars, z-index tiers, custom theme duplication/WCAG warning, 71 icons + Group 33/36 notes, zero `<title>`/`title=`). | `cargo test -p idle-theme-studio`, `cargo xtask check` (`10/10 PASS`, `0 errors, 0 warnings`). |
| **Wave S3**<br>Views 3 & 5 | Implement **Component Gallery** (all 5 categories, live state toggles, interactive `ItModal`, `ItDrawer`, `ItPopover`, `ItInfoTip`, `ItToastStack`) and **Density & Layout Lab** (side-by-side `ItDensityZone` dashboard vs `idle-sync` media header, `Liquid` vs `Crisp` compare, `data-it-inspect="spacing"` visual overlay inspector + token legend). | `views/component_gallery.rs`, `views/component_gallery_ext.rs`, `views/density_lab.rs`, `views/density_lab_panes.rs`, `styles/studio.css` (inspector polish if needed), `views/mod.rs` | `studio_views_b_tests.rs` (part 1): headless `dioxus-ssr` tests for Views 3 & 5 verifying all 5 categories, live open states for Modal/Drawer/Popover/Toast, `data-it-density="comfortable"` + `"compact"` zones, and `data-it-inspect="spacing"` attribute + chips. | `cargo test -p idle-theme-studio`, `cargo xtask check` (`10/10 PASS`, `0 errors, 0 warnings`). |
| **Wave S4**<br>Views 6, 7 & Release Build | Implement **Settings Panel Preview** (4-app simulator hosting live `ItAppearanceSettingsPanel` incl. `idle-market` dual-profile & label overrides) and **Guardrail Contract Inspector** (live manifest KPIs, `IT001`–`IT012`, 4 allowlists, `[IDLE-THEME PROPOSAL]`, raw artifact viewer + SHA-256). Complete full 7-view SSR contract audit and release build. | `views/settings_preview.rs`, `views/contract_inspector.rs`, `views/mod.rs`, `tests/studio_views_b_tests.rs` | `studio_views_b_tests.rs` (part 2): all 4 app simulator profiles (`idle-market` dual-profile + `KIT Violet` override, `idle-sim-craft` `CyanPulse`, `idle-resource` telemetry labels, `idle-sync` crisp), View 7 manifest/rules/proposal assertions, plus global 7-view sweep (Single-Tooltip, Button Parity, zero raw `#hex`/`px` inline styles, zero `.it-*` unregistered classes). | `cargo test -p idle-theme-studio`, `cargo test -p idle-theme-studio --no-default-features --lib --tests`, `cargo xtask check` (`10/10 PASS`), `cargo build --release -p idle-theme-studio`. |

---

## 5. Verification & Acceptance Gates

### 5.1 Automated Verification Commands

Run in sequence at Phase 3 final acceptance (all must exit `0`):

```powershell
# 1. Headless unit & 7-view dioxus-ssr tests (default features)
cargo test -p idle-theme-studio

# 2. Verify headless library/test compilation without desktop/WebView2 feature
cargo test -p idle-theme-studio --no-default-features --lib --tests

# 3. Full 10-step workspace acceptance gate (fmt, clippy, tests, IT001-IT012 lint, 8/8 determinism, 16x11 WCAG, purity, hygiene)
cargo xtask check

# 4. Explicit dependency purity spot-checks
cargo tree -p idle-theme-dioxus --edges normal
cargo tree -p idle-theme-core --edges normal --depth 1

# 5. Optimized desktop workbench binary build
cargo build --release -p idle-theme-studio
```

**Expected pass criteria:**
- `cargo xtask check`: `10/10 passed` (includes `idle-theme-check lint`: `0 errors, 0 warnings`; `verify-determinism`: `8/8 artifacts match SHA-256`; `verify-wcag`: `16x11, 0 failures`; `dependency-purity`: `idle-theme-core=[serde,thiserror] idle-theme-icons=[] idle-theme-css=[idle-theme-core] idle-theme-dioxus=headless`; `repo-hygiene`: `0 issues`).
- `cargo build --release -p idle-theme-studio`: succeeds cleanly with zero warnings, producing the optimized desktop executable under `target/release/`.

### 5.2 Manual Visual Smoke-Test Checklist (`.run/1_Run_Studio_Release.run.xml`)

Run after Wave S4 builds cleanly:

- [ ] **Zero-Flash Boot (Dark & Light):** Launch `.run/1_Run_Studio_Release.run.xml` on default dark theme (`idle-midnight`), confirm zero white flash before first paint. Switch to `idle-daylight`, close, reopen, and confirm zero dark flash before first paint.
- [ ] **Window Geometry:** Confirm window title reads `Idle Theme Studio`, opens near `1360x860`, and resists resizing below `960x640` with clean scrolling/wrapping.
- [ ] **Global Live Toolbar:** Toggle theme selector, Dark/Light button, `Comfortable`/`Compact`, `Liquid`/`Subtle`/`Crisp`, and reduced-motion / reduced-transparency switches; confirm instant live updates across topbar, sidebar, and active view.
- [ ] **View 1 (Overview & Tokens):** Inspect all 20 palette swatches, tabular `.it-num` alignment, spacing ruler bars (`4px`–`32px`), corner radius reaction (`Sharp`/`Modern`/`Soft`), and z-index table; click copy on a token and verify toast + pasted `var(--it-*)`.
- [ ] **View 2 (Theme Editor):** Duplicate a built-in theme, edit several palette slots to intentionally trigger a `< 4.5:1` WCAG warning banner, test `mint-frost` and `lime-spark` swatches, test JSON export/re-import, copy Rust palette snippet, and save an export to `%LOCALAPPDATA%\idle-theme-studio\exports\`.
- [ ] **View 3 (Component Gallery):** Toggle `disabled`, `loading`, `error`, and `Sm`/`Default`; open and dismiss `ItModal` (click scrim + `Escape`), `ItDrawer` (Push & Overlay), `ItPopover`, `ItInfoTip`, and push at least 2 `ItToast` notifications.
- [ ] **View 4 (Icon Browser):** Search icons, filter across categories and groups (check Group 33 `.it-dot` and Group 36 brand boundary), switch optical sizes `14`/`16`/`20`/`24px`, flip Decorative vs Labeled ARIA inspector, and verify all 3 copy buttons (`IconId::...`, slug, `createItIcon(...)`).
- [ ] **View 5 (Density & Layout Lab):** Confirm side-by-side `Comfortable` dashboard chrome vs `Compact`/`Crisp` `idle-sync`-style media header with push drawer. Toggle **Spacing & Padding Overlay Inspector** (`data-it-inspect="spacing"`) and confirm color-coded margin/padding/gap/hit-target guides and token badges appear cleanly.
- [ ] **View 6 (Settings Panel Preview):** Cycle through all 4 app profiles (`idle-market`, `idle-resource`, `idle-sync`, `idle-sim-craft`). Confirm `idle-market` displays dual-profile tabs (`Standard` | `KIT (31d)`) + `KIT Violet (31d Compliance)`, `idle-sim-craft` defaults to `CyanPulse`, `idle-resource` shows telemetry series labels, and `idle-sync` defaults to `Crisp`.
- [ ] **View 7 (Guardrail Contract Inspector):** Confirm live KPI counts (`16`, `11`, `71 / 36`, `167 / 175`), `IT001`–`IT012` table, 4 allowlisted namespaces (incl. `--status-cliff`), copyable `[IDLE-THEME PROPOSAL]` template, and raw `AI_UI_CONTRACT.md` / `manifest.json` SHA-256 display.
- [ ] **Persistence & Clean Repo:** Close and relaunch Studio to confirm last view, sidebar state, theme, and custom theme persisted in `%LOCALAPPDATA%\idle-theme-studio\studio_state.json`. Run `git status --short` and verify zero dirty files were written into the repository by running Studio.
