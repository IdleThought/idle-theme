# 001 — Core & Guardrails Implementation Plan (`idle-theme` Phase 2)

- **Phase:** Phase 2B — Core Crates, Dioxus Primitives, Linter, Exporters & Workspace Tooling
- **Status:** Ready for Peer Review (Implementation not started yet; no `Cargo.toml`, `.rs`, `.css`, or `.run.xml` files created)
- **Public Remote:** `https://github.com/IdleThought/idle-theme.git` (plain HTTPS Git tag consumption; zero BuildKit SSH/PAT wiring required)
- **Locked Toolchain:** Rust Edition `2024`, Cargo Resolver `3`, MSRV `1.95`, `#![forbid(unsafe_code)]`, zero Node.js/npm, zero external font CDNs (`COEP: require-corp`), UTF-8 (no BOM), LF-only (`\n`), strict file-size caps (`.css <= 350`, `main.rs <= 150`, `lib.rs`/`mod.rs <= 120`, other `.rs <= 400`, `*_tests.rs <= 600`)
- **Companion Specs:** [001-architecture.md](../spec/001-architecture.md) · [002-tokens-density-guidelines.md](../spec/002-tokens-density-guidelines.md) · [003-component-icon-catalog.md](../spec/003-component-icon-catalog.md)

---

## 1. Scope & Non-Goals

### 1.1 In Scope (Phase 2B)

- **Root workspace scaffolding & hygiene:**
  - `Cargo.toml`, `Cargo.lock` (generated on first `cargo` command), `clippy.toml`, `rustfmt.toml`, `.editorconfig`, `.gitignore`, `.cargo/config.toml`, `.idle-theme-check.toml`, `README.md`.
  - `.gitignore` explicitly ignores local-only artifacts while keeping shared IDE run configs and generated contracts tracked:
    - Ignored: `target/`, `docs/spec/000-ecosystem-audit.md`, `docs/spec/000-ecosystem-inventory.json`, `.idea/workspace.xml`, `.idea/shelf/`, `.idea/dataSources/`, `.cargo/config.local.toml`, `*.log`, `*.tmp`, `**/*.rs.bk`.
    - Tracked: `.run/*.run.xml`, `.cargo/config.toml` (`[alias]` only), `Cargo.lock`, `ai/`, `ts/`, `docs/spec/001-*.md`..`003-*.md`, `docs/plans/*.md`.
- **Workspace crates (6 active members in Phase 2):**
  1. `crates/idle-theme-core`
  2. `crates/idle-theme-css`
  3. `crates/idle-theme-icons`
  4. `crates/idle-theme-dioxus`
  5. `crates/idle-theme-check`
  6. `xtask`
- **Deterministic generated artifacts:**
  - `ai/AI_UI_CONTRACT.md` and `ai/manifest.json` (exported by `idle-theme-check export-contract`).
  - `ts/` bridge exports for `idle-sync` (`idle-theme.css`, `idle-theme-toast.css`, `tokens.ts`, `icons.ts`, `theme_types.ts`, `theme_apply.ts`, exported by `idle-theme-check export-ts`).
- **IDE Run Configurations:**
  - All 8 committed IntelliJ/RustRover `.run/*.run.xml` files.

### 1.2 Deferred to Phase 3 (`docs/plans/002-studio-ui-plan.md`)

- **`crates/idle-theme-studio` desktop workbench UI** (7 interactive views, box-model overlay inspector, native `rfd` save dialogs).
- **Handling Recommendation: Deferred Workspace Member (not a stub crate).**
  - Keep `[workspace].members` strictly at the 6 Phase 2 crates, with `"crates/idle-theme-studio"` documented in a commented Phase 3 line inside root `Cargo.toml`.
  - **Why deferred member beats stub crate:**
    1. Keeps `dioxus/desktop`, `wry`, `tao`, `webview2-com`, and `webkit2gtk` completely out of Phase 2 `Cargo.lock` and CI builds.
    2. Avoids throwaway dummy `fn main()` scaffolding and fake `Cargo.toml` manifests that trigger unnecessary Clippy/hygiene churn.
    3. Proves clean headless Linux Docker compilation across 100% of Phase 2 crates with zero GTK/X11/WebView2 system libraries.
  - `.run/1_Run_Studio_Release.run.xml` and `.run/2_Run_Studio_Debug.run.xml` are still committed in Wave 6 so the 8-config layout matches `001-architecture.md` §5.5; they become active in Phase 3, while `.run/3_*` through `.run/8_*` execute and pass in Wave 6.

### 1.3 Non-Goals

- Zero modifications to consuming repositories (`idle-market`, `idle-resource`, `idle-sync`, `idle-sim-craft`) — migrations happen in Phase 4.
- Zero OS/Win32/DWM FFI (`AppsUseLightTheme`, `DWMWA_USE_IMMERSIVE_DARK_MODE`) inside `idle-theme`.
- Zero external icon packages (`lucide`, `phosphor`, `dioxus-free-icons`, npm packages).
- Zero Node.js, npm, Tailwind, PostCSS, Sass, or `dx` CLI inside `idle-theme`.
- Zero external font CDNs, `@import http...`, or third-party stylesheet URLs.
- Zero `--status-cliff` entry inside `LEGACY_ALIAS_CSS` (explicitly allowlisted in `idle-sim-craft`'s `assets/styles/domain_nikke.css`).

---

## 2. Concrete File Tree & Module Contracts

```text
idle-theme/
├── Cargo.toml                           # Workspace root (6 active Phase 2 members; Studio commented for Phase 3)
├── Cargo.lock                           # Generated & committed on Wave 1 build
├── clippy.toml                          # too-many-lines=150, too-many-arguments=8, cognitive-complexity=30
├── rustfmt.toml                         # edition=2024, newline_style=Unix, max_width=100
├── .editorconfig                        # UTF-8, LF, trailing newline, 4-space Rust, 2-space CSS/JSON/TOML/XML/TS
├── .gitignore                           # Ignores target/, 000-ecosystem-*, .idea/workspace.xml, config.local.toml
├── .idle-theme-check.toml               # Self-lint config (allowlists palettes_*.rs color literals only)
├── README.md                            # Quickstart, HTTPS git-tag snippet, Wave status, local [patch] recipe
├── .cargo/
│   └── config.toml                      # [alias] xtask = "run --package xtask --"
├── .run/                                # 8 committed CargoCommandRunConfiguration XMLs
│   ├── 1_Run_Studio_Release.run.xml     # Phase 3 target
│   ├── 2_Run_Studio_Debug.run.xml       # Phase 3 target
│   ├── 3_Check_Workspace_All.run.xml
│   ├── 4_Test_Workspace_All.run.xml
│   ├── 5_Check_Clippy_Workspace.run.xml
│   ├── 6_Export_AI_Contract.run.xml
│   ├── 7_Export_TS_Bridge.run.xml
│   └── 8_Release_Prep_DryRun.run.xml
├── ai/                                  # Generated by idle-theme-check export-contract
│   ├── AI_UI_CONTRACT.md                # <= 250 lines + verbatim Stop-and-Propose Protocol
│   └── manifest.json                    # Sorted keys, programmatic WCAG 2.1 ratios
├── ts/                                  # Generated by idle-theme-check export-ts (idle-sync bridge)
│   ├── idle-theme.css
│   ├── idle-theme-toast.css
│   ├── tokens.ts
│   ├── icons.ts                         # Trusted-Types-safe createElementNS builder
│   ├── theme_types.ts
│   └── theme_apply.ts
├── docs/
│   ├── spec/
│   │   ├── 000-ecosystem-audit.md       # Local-only (gitignored)
│   │   ├── 000-ecosystem-inventory.json # Local-only (gitignored)
│   │   ├── 001-architecture.md
│   │   ├── 002-tokens-density-guidelines.md
│   │   └── 003-component-icon-catalog.md
│   └── plans/
│       ├── .gitkeep
│       └── 001-core-and-guardrails-plan.md
├── crates/
│   ├── idle-theme-core/                 # Pure Rust: serde + thiserror (optional json feature, default=[])
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs                   # <= 120 lines: #![forbid(unsafe_code)] + public re-exports
│   │   │   ├── error.rs                 # <= 120 lines: ThemeError (thiserror)
│   │   │   ├── color.rs                 # <= 260 lines: Rgb8, Rgba8, HexColor, const zero-alloc pixel helpers
│   │   │   ├── wcag.rs                  # <= 280 lines: relative_luminance, contrast_ratio, WcagReport, AccentContrastMeter
│   │   │   ├── palette.rs               # <= 280 lines: ThemePalette (20 slots + dual series aliases)
│   │   │   ├── palettes_dark.rs         # <= 360 lines: 10 canonical dark ThemeDefinition consts
│   │   │   ├── palettes_light.rs        # <= 260 lines: 6 canonical light ThemeDefinition consts
│   │   │   ├── swatches.rs              # <= 240 lines: AccentSwatchId (11 polarity-aware) + legacy 8 map
│   │   │   ├── config.rs                # <= 320 lines: enums, VibeTweaks, ThemeConfig, LegacyOrCanonicalTheme, AppThemeDefaults
│   │   │   ├── resolve.rs               # <= 280 lines: ResolvedTheme, effective_palette, canvas_rgba, distinct profiles
│   │   │   └── registry.rs              # <= 240 lines: ThemeId, alias map, ThemeRegistry, JSON helpers (cfg feature="json")
│   │   └── tests/
│   │       ├── core_parity_tests.rs     # <= 600 lines: 16x20 exact hex parity + display names + alias resolution
│   │       ├── wcag_tests.rs            # <= 400 lines: AA/AAA matrix across 16 themes x 11 swatches + auto-ink
│   │       └── serde_compat_tests.rs    # <= 500 lines: idle-market, idle-resource, idle-sync, idle-sim-craft fixtures
│   ├── idle-theme-css/                  # Pure Rust: zero-bundler static CSS + dynamic :root/.it-preview-scope emitter
│   │   ├── Cargo.toml
│   │   ├── styles/                      # Every CSS file strictly <= 350 lines, zero raw colors, zero CDN URLs
│   │   │   ├── tokens.css               # --it-* structural, typography, 4/8px spacing, radii, shadows, motion, z, oklch, data-it-*
│   │   │   ├── legacy_aliases.css       # Opt-in bridge (explicitly excludes --status-cliff)
│   │   │   ├── base.css                 # Scrollbars, focus-visible, .it-num, reduced-motion, reduced-transparency
│   │   │   ├── shell.css                # .it-topbar, .it-sidebar, .it-footer, .it-strip, .it-split-pane, .it-settings-shell
│   │   │   ├── containers.css           # .it-card, .it-kpi, .it-disclosure, .it-tabs
│   │   │   ├── controls_buttons.css     # .it-btn, .it-icon-btn, .it-segmented, .it-switch, .it-checkbox, .it-radio-card
│   │   │   ├── controls_inputs.css      # .it-input, .it-textarea, .it-select-wrap, .it-slider, .it-slide-confirm, .it-color-picker
│   │   │   ├── data.css                 # .it-table, .it-badge, .it-dot, .it-progress, .it-chart-frame, .it-console
│   │   │   ├── overlays.css             # .it-modal, .it-drawer, .it-infotip, .it-popover, .it-banner, .it-empty, .it-spinner, .it-skeleton
│   │   │   ├── settings.css             # ItAppearanceSettingsPanel layout, .it-preview-scope, theme grid, WCAG meter
│   │   │   └── toast.css                # Lightweight floating toast stylesheet (idle-sync toast.html)
│   │   ├── src/
│   │   │   ├── lib.rs                   # <= 120 lines: &'static str constants + bundle concat + re-exports
│   │   │   ├── emit.rs                  # <= 300 lines: EmitOptions, ScopeTarget, SeriesNamespace, emit_theme_css()
│   │   │   └── catalog.rs               # <= 260 lines: PLANE2_LEAF_SELECTORS, DEFINED_IT_VARS, DEFINED_IT_CLASSES
│   │   └── tests/
│   │       └── css_tests.rs             # <= 500 lines: line caps, determinism, legacy alias (--status-cliff absent), no nested blur
│   ├── idle-theme-icons/                # Zero required deps (optional serde)
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs                   # <= 120 lines: IconId (#[non_exhaustive]), IconSize, IconCategory, ALL_ICONS
│   │   │   ├── spec.rs                  # <= 220 lines: SvgPrimitive, IconSpec, slug/aria lookup
│   │   │   ├── render.rs                # <= 180 lines: pure-Rust SVG string serializer (escaping + ARIA rules)
│   │   │   ├── defs_nav.rs              # <= 360 lines: navigation, chrome, arrows, chevrons, sort glyphs
│   │   │   ├── defs_actions.rs          # <= 380 lines: actions, media playback, feedback, file/copy/delete glyphs
│   │   │   ├── defs_domain.rs           # <= 360 lines: hardware monitors, telemetry, safety, messaging glyphs
│   │   │   └── defs_lab.rs              # <= 340 lines: lab & strategy glyphs (Group 28)
│   │   └── tests/
│   │       └── icon_tests.rs            # <= 400 lines: 71 variants, [2,22] viewBox bounds, stroke/cap/join, ARIA, no <title>
│   ├── idle-theme-dioxus/               # dioxus 0.7.10 (default-features = false; zero desktop/GTK/WebView)
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs                   # <= 120 lines: public component re-exports
│   │   │   ├── provider.rs              # <= 240 lines: ItThemeProvider, ItThemeContext, use_it_theme, inject_base_css
│   │   │   ├── icon.rs                  # <= 140 lines: ItIcon rendering typed SvgPrimitive RSX (no innerHTML)
│   │   │   ├── shell.rs                 # <= 380 lines: ItTopBar, ItSidebar, ItStatusFooter, ItContextualStrip, ItSplitPane, ItSettingsShell
│   │   │   ├── containers.rs            # <= 320 lines: ItCard, ItKpiTile, ItDisclosure, ItTabBar
│   │   │   ├── controls_buttons.rs      # <= 380 lines: ItButton, ItIconButton, ItSegmented, ItSwitch, ItCheckbox, ItRadioCard
│   │   │   ├── controls_inputs.rs       # <= 380 lines: ItInput, ItTextarea, ItSelect, ItSlider, ItSlideToConfirm, ItColorPicker
│   │   │   ├── data.rs                  # <= 380 lines: ItDataTable, ItBadge, ItProgressBar, ItChartFrame, ItLogConsole
│   │   │   ├── overlays.rs              # <= 380 lines: ItModal, ItDrawer, ItInfoTip, ItPopover, ItToast, ItBanner, ItEmptyState, ItSpinner, ItSkeleton
│   │   │   └── settings/
│   │   │       ├── mod.rs               # <= 120 lines: ItAppearanceSettingsPanel props & section composition
│   │   │       ├── preview.rs           # <= 280 lines: .it-preview-scope mini-shell + 4-series SVG chart
│   │   │       ├── gallery.rs           # <= 340 lines: Dark/Light/Custom grid + 11 swatches + 2-part WCAG meter
│   │   │       ├── controls.rs          # <= 320 lines: Appearance, Glass, Glow, Corners, Density, Font Scale, Vibe Tweaks
│   │   │       └── studio_editor.rs     # <= 380 lines: 20-slot editor, duplicate/import/export JSON, 2-step delete
│   │   └── tests/
│   │       ├── primitives_ssr_tests.rs  # <= 600 lines: dioxus-ssr render + ARIA + parity across 5 categories
│   │       └── settings_panel_tests.rs  # <= 500 lines: panel sections, dual-profile toggle, WCAG warning, cyan-pulse
│   ├── idle-theme-check/                # Lib + CLI linter (IT001..IT012), contract & TS bridge exporter
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs                   # <= 120 lines: public API for xtask & library consumers
│   │   │   ├── main.rs                  # <= 150 lines: CLI (lint, export-contract, export-ts, verify-wcag)
│   │   │   ├── config.rs                # <= 260 lines: .idle-theme-check.toml parser & glob matchers
│   │   │   ├── model.rs                 # <= 200 lines: Severity, LintRuleId, Violation, LintReport
│   │   │   ├── scan/
│   │   │   │   ├── mod.rs               # <= 120 lines: file walker & line/encoding reader
│   │   │   │   ├── css.rs               # <= 360 lines: zero-dep W3C-subset CSS tokenizer & selector stack
│   │   │   │   ├── rust.rs              # <= 360 lines: syn + proc-macro2 AST & rsx! token scanner
│   │   │   │   └── web.rs               # <= 280 lines: comment/string-aware HTML/JS/TS scanner
│   │   │   ├── rules/
│   │   │   │   ├── mod.rs               # <= 120 lines: rule registry & dispatch
│   │   │   │   ├── tokens.rs            # <= 340 lines: IT001, IT002, IT007, IT009
│   │   │   │   ├── ui_a11y.rs           # <= 360 lines: IT003, IT004, IT005, IT006
│   │   │   │   └── safety_arch.rs       # <= 320 lines: IT008, IT010, IT011, IT012
│   │   │   ├── contract.rs              # <= 380 lines: ai/AI_UI_CONTRACT.md + ai/manifest.json exporter
│   │   │   ├── component_meta.rs        # <= 320 lines: canonical ComponentSpec catalog for manifest.json
│   │   │   └── export_ts.rs             # <= 380 lines: deterministic ts/ bridge generator
│   │   └── tests/
│   │       ├── fixtures/                # Realistic positive/negative fixtures modeled on all 4 Idle* apps
│   │       ├── lint_rules_tests.rs      # <= 600 lines: IT001..IT012 positive & negative coverage
│   │       └── export_determinism_tests.rs # <= 400 lines: double-run SHA-256 parity + WCAG manifest math
│   └── ...                              # (idle-theme-studio deferred to Phase 3)
└── xtask/                               # Pure-Rust workspace automation CLI
    ├── Cargo.toml
    └── src/
        ├── main.rs                      # <= 150 lines: check, lint, export-contract, export-ts, verify-determinism, bump, release-prep
        ├── check.rs                     # <= 320 lines: tests, clippy, self-lint, WCAG, LF/size, contract freshness
        ├── export.rs                    # <= 220 lines: contract, TS bridge, double-run determinism check
        └── release.rs                   # <= 260 lines: bump + release-prep dry-run checklist & consumer snippet
```

### 2.1 Root Configuration Specifications

| File | Required Settings |
| :--- | :--- |
| **`Cargo.toml`** | `[workspace]` `resolver = "3"`, `members = ["crates/idle-theme-core", "crates/idle-theme-css", "crates/idle-theme-icons", "crates/idle-theme-dioxus", "crates/idle-theme-check", "xtask"]` (comment: `"crates/idle-theme-studio"` deferred to Phase 3). `[workspace.package]` `version = "0.1.0"`, `edition = "2024"`, `rust-version = "1.95"`, `repository = "https://github.com/IdleThought/idle-theme"`. `[workspace.lints.rust]` `unsafe_code = "forbid"`, `missing_debug_implementations = "warn"`. `[workspace.lints.clippy]` `all = "warn"`, `too_many_lines = "warn"`. `[profile.release]` `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`. |
| **`.gitignore`** | `target/`, `docs/spec/000-ecosystem-audit.md`, `docs/spec/000-ecosystem-inventory.json`, `.idea/workspace.xml`, `.idea/shelf/`, `.idea/dataSources/`, `.cargo/config.local.toml`, `*.log`, `*.tmp`, `**/*.rs.bk` (explicitly does **not** ignore `.run/` or `.cargo/config.toml`). |
| **`.editorconfig`** | `root = true`; `[*]`: `charset = utf-8`, `end_of_line = lf`, `insert_final_newline = true`, `trim_trailing_whitespace = true`; `[*.rs]`: `indent_size = 4`; `[*.{css,json,toml,xml,ts,md}]`: `indent_size = 2`. |
| **`rustfmt.toml`** | `edition = "2024"`, `newline_style = "Unix"`, `max_width = 100`. |
| **`clippy.toml`** | `too-many-lines-threshold = 150`, `too-many-arguments-threshold = 8`, `cognitive-complexity-threshold = 30`. |
| **`.cargo/config.toml`** | `[alias]` `xtask = "run --package xtask --"` (no `[patch]` entries). |
| **`.idle-theme-check.toml`** | Self-check config scanning `crates/idle-theme-css/styles` and `crates/idle-theme-core/src` with `legacy_stage = "strict"`, `allow_color_files = ["crates/idle-theme-core/src/palettes_dark.rs", "crates/idle-theme-core/src/palettes_light.rs", "crates/idle-theme-core/src/swatches.rs", "crates/idle-theme-core/src/wcag.rs"]`, `allow_layout_files = ["crates/idle-theme-css/styles/tokens.css"]`. |

### 2.2 `idle-theme-core` Contract

- **Dependencies:** `serde = { version = "1", features = ["derive"] }`, `thiserror = "2"`, optional `serde_json = { version = "1", optional = true }`.
- **Features:** **`default = []`**, `json = ["dep:serde_json"]`.
  - Why `default = []`: keeps `cargo tree -p idle-theme-core` strictly at `serde` + `thiserror` only (zero JSON parser bloat for callers that only need pixel/palette structs). `serde_json` sits in `[dev-dependencies]` for fixture testing and is enabled by `idle-theme-check` and `idle-theme-dioxus`.
- **Key Public Types & Functions:**
  - **Color (`color.rs`):** `Rgb8 { r: u8, g: u8, b: u8 }`, `Rgba8 { r: u8, g: u8, b: u8, a: u8 }`, `HexColor(Rgb8)` (`Copy`, `Eq`, `Hash`, custom `#rrggbb` serde). Zero-alloc `const fn` accessors: `from_rgb`, `as_rgb(self) -> Rgb8`, `as_rgb_array(self) -> [u8; 3]`, `as_rgba(self, alpha: u8) -> Rgba8`, `as_rgba_array(self, alpha: u8) -> [u8; 4]`, `as_bgra_premul(self, alpha: u8) -> [u8; 4]`, `to_colorref(self) -> u32`, `as_hex_array(self) -> [u8; 7]` (stack buffer), `to_hex_string(self) -> String` (allocating convenience only).
  - **WCAG 2.1 (`wcag.rs`):** `WcagGrade::{Aaa, Aa, AaLarge, Fail}`, `ContrastPair { label: &'static str, ratio: f64, grade: WcagGrade }`, `WcagReport` (with `pub type ThemeContrastReport = WcagReport;`), `AccentContrastMeter { on_surface: ContrastPair, ink_on_accent: ContrastPair, recommended_ink: HexColor }`, `relative_luminance(Rgb8) -> f64` (exact WCAG 2.1 threshold `0.04045`, divisor `12.92`, exponent `2.4`), `contrast_ratio(Rgb8, Rgb8) -> f64`, `accent_ink_for_color(Rgb8) -> HexColor` (chooses `#120d24` vs `#ffffff` by higher ratio), `evaluate_theme_wcag(&ThemeDefinition) -> WcagReport`, `evaluate_accent_meter(accent: Rgb8, surface: Rgb8) -> AccentContrastMeter`, `round2(f64) -> f64`.
  - **Palette (`palette.rs`, `palettes_dark.rs`, `palettes_light.rs`):**
    - `ThemePalette` with 20 `HexColor` fields (`bg_canvas`, `bg_surface`, `bg_elevated`, `border_default`, `text_primary`, `text_secondary`, `text_muted`, `accent_primary`, `accent_secondary`, `status_safe`, `status_warn`, `status_danger`, `series_1`..`series_8`).
    - Dual `#[serde(alias = ...)]` compatibility on `series_1`..`series_8`:
      - `series_1`: `series_price`, `series_cpu`
      - `series_2`: `series_vwap`, `series_ram`
      - `series_3`: `series_bull`, `series_gpu`
      - `series_4`: `series_spy`, `series_net_down`
      - `series_5`: `series_shadow`, `series_net_up`
      - `series_6`: `series_volume`, `series_disk`
      - `series_7`: `series_bear`, `series_temp`
      - `series_8`: `series_signal`, `series_pinned`
    - Exactly **16 locked built-in themes** (`BUILTIN_THEMES: &[ThemeDefinition]`): 10 Dark (`idle-midnight`, `obsidian-emerald`, `midnight-cobalt`, `aurora-rose`, `kit-violet-dark` display name `"Royal Violet"`, `oled-stealth`, `tokyo-night`, `catppuccin-mocha`, `nord-frost`, `amber-terminal`) + 6 Light (`idle-daylight`, `frosted-quartz`, `kit-violet-light` display name `"Royal Violet Daylight"`, `catppuccin-latte`, `warm-paper`, `nord-snow`), using exact canonical hexes from `002-tokens-density-guidelines.md` §2.2.1–2.2.2.
  - **Swatches (`swatches.rs`):** `AccentSwatchId` (11 canonical IDs retaining both `mint-frost` and `lime-spark`), `AccentSwatch { id, name, dark_hex, light_hex }`, `BUILTIN_SWATCHES: &[AccentSwatch; 11]`, `resolve_legacy_swatch(id: &str) -> Option<AccentSwatchId>` mapping all 8 `idle-resource` single-hex presets (`electric-sky -> cyan-pulse`, `emerald -> obsidian-emerald`, `violet -> soft-lavender`, `amber-gold -> amber-gold`, `rose -> aurora-rose`, `cyan -> electric-teal`, `tangerine -> coral-flame`, `cobalt -> sapphire-ice`).
  - **Config & Defaults (`config.rs`):** `ThemeKind`, `AppearanceMode`, `GlassIntensity`, `AmbientGlowLevel`, `CornerStyle`, `Density`, `LineStrokeStyle`, `AreaFillOpacity`, `ChartColorMode`, `VibeTweaks` (`clamp_font_scale` `85..=135`), `ThemeConfig` (`#[serde(default)]`), `LegacyOrCanonicalTheme` (deserializes `"dark"`/`"light"` or nested `ThemeConfig` for `idle-sim-craft`), `AppThemeDefaults` + const presets:
    - `IDLE_MARKET_DEFAULTS` (`Liquid`, `Subtle`, `Modern`, `Comfortable`, `supports_dual_profile = true`, `default_accent_swatch_id = None`)
    - `IDLE_RESOURCE_DEFAULTS` (`Crisp`, `Off`, `Modern`, `Comfortable`, `supports_dual_profile = false`, `default_accent_swatch_id = None`)
    - `IDLE_SYNC_DEFAULTS` (`Crisp`, `Subtle`, `Modern`, `Comfortable`, `supports_dual_profile = false`, `default_accent_swatch_id = None`)
    - `IDLE_SIM_CRAFT_DEFAULTS` (`Crisp`, `Off`, `Modern`, `Comfortable`, `supports_dual_profile = false`, `default_accent_swatch_id = Some("cyan-pulse")`)
  - **IDs, Registry & Resolution (`registry.rs`, `resolve.rs`):**
    - `ThemeId(Cow<'static, str>)` validated `1..=64` ASCII `[a-z0-9_-]`; `resolve_theme_alias` maps `"dark" -> "idle-midnight"`, `"light" -> "idle-daylight"`.
    - `ThemeDefinition { id: ThemeId, name: Cow<'static, str>, kind: ThemeKind, palette: ThemePalette, is_builtin: bool }`.
    - `ThemeRegistry` (zero-alloc built-in lookup + custom `Vec<ThemeDefinition>` CRUD, `from_json_str` / `to_json_pretty` gated on `cfg(feature = "json")`).
    - `ResolvedTheme` (`Copy` palette + `ThemeKind` + modifiers + `font_scale_pct` + `effective_palette()`, `canvas_rgba()`, `canvas_rgba_tuple()`, `accent_ink()`, `status_inks()`), `resolve_theme(config, registry, defaults, os_prefers_dark) -> ResolvedTheme`, `enforce_distinct_profile_themes()`.

### 2.3 `idle-theme-css` Contract

- **Dependencies:** `idle-theme-core` only (`default = []`).
- **Static CSS Constants (`&'static str` via `include_str!` + `concat!`):**
  - `TOKENS_CSS`, `LEGACY_ALIAS_CSS`, `BASE_CSS`, `SHELL_CSS`, `CONTAINERS_CSS`, `CONTROLS_BUTTONS_CSS`, `CONTROLS_INPUTS_CSS`, `CONTROLS_CSS` (concat), `DATA_CSS`, `OVERLAYS_CSS`, `SETTINGS_PANEL_CSS`, `COMPONENTS_CSS` (concat of `BASE`+`SHELL`+`CONTAINERS`+`CONTROLS`+`DATA`+`OVERLAYS`), `TOAST_CSS`, `BASE_BUNDLE_CSS` (concat of `TOKENS`+`COMPONENTS`+`SETTINGS_PANEL`).
- **Key Stylesheet Guarantees:**
  - `tokens.css`: 4px/8px Material spacing tokens (`--it-space-0..8`), typography stacks (local/system only, zero CDN fonts), radii (`sharp`/`modern`/`soft`), shadows, motion, z-index tiers, `color-mix(in oklch, ...)` derived tokens, scoped to **`:root, .it-preview-scope`**.
  - `data-it-density="compact"` works on **any subtree element** (zone override for `idle-sync` 44px bar / 40px strips / 340px drawer and `idle-resource` Mini HUD).
  - `data-it-glass`: `liquid` (`20px`/`180%`), `subtle` (`12px`/`145%`), `crisp` (`0px`/`100%`, `backdrop-filter: none`). `backdrop-filter` appears **strictly** on Plane 2 leaf selectors (`PLANE2_LEAF_SELECTORS`: `.it-topbar::before`, `.it-sidebar::before`, `.it-popover`, `.it-infotip-popover`) — never on Plane 1 `.it-card`, `.it-modal`, or nested descendants.
  - `@media (prefers-reduced-transparency: reduce)` collapses all glass modes to `Crisp` (`100%` opaque, `0px` blur); `@media (prefers-reduced-motion: reduce)` collapses transitions to `0ms`.
  - `legacy_aliases.css`: maps legacy unprefixed vars to `--it-*` for Phase 4 Stage A migration, **explicitly excluding `--status-cliff`** (verified by unit test).
  - Zero broad element resets using `!important` (keeps `idle-sim-craft` `/auth/blablalink-popup` isolated).
- **Dynamic Emitter (`emit.rs`):**
  - `ScopeTarget`: `Root` | `PreviewScope` | `Selector(&'a str)`.
  - `SeriesNamespace`: `None` | `Market` (`--series-price..signal` + `-fill`) | `Telemetry` (`--series-cpu..pinned` + `-fill`).
  - `EmitOptions { scope, series_namespace, emit_legacy_aliases }`.
  - `emit_theme_css(resolved: &ResolvedTheme, opts: &EmitOptions) -> String` (deterministic key order, `color-scheme`, 20 palette slots, auto-inks, chart stroke/area vars, `--it-font-scale` / root `font-size`).
- **Introspection Catalog (`catalog.rs`):**
  - Exports `PLANE2_LEAF_SELECTORS: &[&str]`, `DEFINED_IT_VARS: &[&str]`, `DEFINED_IT_CLASSES: &[&str]`, `LEGACY_UNPREFIXED_PREFIXES: &[&str]` consumed directly by `idle-theme-check` (`IT007`, `IT008`, `IT009`) and `export-contract` so CSS tokens and linter rules can never drift.

### 2.4 `idle-theme-icons` Contract

- **Dependencies:** None required (`default = []`, optional `serde = ["dep:serde"]`).
- **Uniform Geometry:** `viewBox="0 0 24 24"`, `[2, 22]` safe drawing grid, `fill="none"`, `stroke="currentColor"`, `stroke-width="1.75"`, `stroke-linecap="round"`, `stroke-linejoin="round"` (`fill="currentColor"` only for solid micro-shapes: `Play`, `Stop`, `MoreHorizontal`, `GripVertical`, `StarFilled`).
- **Typed Primitive Model (`spec.rs`):**
  - `SvgPrimitive`: `Path { d: &'static str, filled: bool }`, `Circle { cx, cy, r, filled }`, `Line { x1, y1, x2, y2 }`, `Rect { x, y, width, height, rx, filled }`, `Polyline { points, filled }`, `Polygon { points, filled }`.
  - Enables native RSX SVG elements in `idle-theme-dioxus` (zero `dangerous_inner_html`) and Trusted-Types-safe `createElementNS` generation in `export-ts` (zero `innerHTML`).
- **Complete 36-Group Semantic Coverage (`IconId` `#[non_exhaustive]` — 71 SVG Variants across 34 SVG groups; Group 33 is CSS `.it-dot`; Group 36 is app-owned brand assets):**
  - `defs_nav.rs` (21): `Settings`, `Sun`, `Moon`, `PanelLeft`, `Close`, `Info`, `Search`, `LayoutGrid`, `Home`, `ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `ArrowLeftRight`, `ChevronLeft`, `ChevronRight`, `ChevronDown`, `ChevronUp`, `ChevronsUpDown`, `MoreHorizontal`, `GripVertical`.
  - `defs_actions.rs` (21): `Refresh`, `Play`, `Pause`, `Stop`, `Plus`, `Minus`, `Pin`, `Check`, `AlertTriangle`, `AlertCircle`, `XCircle`, `ExternalLink`, `Star`, `StarFilled`, `Copy`, `Trash`, `Save`, `FolderOpen`, `Download`, `Upload`, `Loader`.
  - `defs_domain.rs` (18): `Terminal`, `Activity`, `Thermometer`, `Zap`, `ShieldCheck`, `Lock`, `KeyRound`, `Send`, `Mail`, `Cpu`, `Memory`, `Gpu`, `Network`, `HardDrive`, `ListTree`, `TrendingUp`, `Tv`, `Layers`.
  - `defs_lab.rs` (11): `Flask`, `Users`, `Swords`, `Crosshair`, `Brain`, `Trophy`, `Dice`, `BarChart`, `LineChart`, `ScrollText`, `Repeat`.
  - **Total verified:** `21 + 21 + 18 + 11 = 71` unique `IconId` variants covering all 36 audited groups in `003-component-icon-catalog.md` §1.3 (`Sliders` deferred to Phase 3 Studio if needed).
- **API:** `IconSize::{Xs=14, Sm=16, Md=20, Lg=24}`, `IconCategory::{Nav, Actions, Domain, Lab}`, `IconSpec { id, slug, category, aria_hint, default_size, primitives }`, `ALL_ICONS: &[IconSpec]`, `IconId::spec(self) -> &'static IconSpec`, `IconId::from_slug(&str) -> Option<IconId>`, `render_svg(id: IconId, size: IconSize, aria_label: Option<&str>) -> String` (decorative emits `aria-hidden="true" focusable="false"`; labeled emits `role="img" aria-label="..."`; never emits `<title>` or HTML `title`).

### 2.5 `idle-theme-dioxus` Contract

- **Dependencies:** `idle-theme-core` (with `features = ["json"]`), `idle-theme-css`, `idle-theme-icons`, `dioxus = { version = "0.7.10", default-features = false, features = ["macro", "hooks", "html", "signals", "document"] }`. Dev-dep: `dioxus-ssr = "0.7.10"`. Feature: `default = []`, `legacy-aliases = []`.
- **Headless Purity:** Zero `dioxus/desktop`, `wry`, `tao`, `gtk`, `webkit2gtk`, or `webview2` dependencies.
- **Canonical Primitives (5 Categories from `003-component-icon-catalog.md` §2.2):**
  - **Provider & Icons:** `ItThemeProvider` (accepts `config`, `registry`, `defaults`, `os_prefers_dark`, `inject_base_css: bool`, `series_namespace`, `theme_label_overrides: BTreeMap<String, String>` for `idle-market` optional `kit-violet-*` label override), `ItThemeContext`, `use_it_theme()`, `ItIcon`.
  - **App Shell (`shell.rs`):** `ItTopBar`, `ItSidebar` (+ `ItNavGroup`, `ItNavItem`), `ItStatusFooter`, `ItContextualStrip`, `ItSplitPane`, `ItSettingsShell`.
  - **Containers (`containers.rs`):** `ItCard` (`Default`/`Elevated`/`Hero`/`Dashed`/`Accent`), `ItKpiTile`, `ItDisclosure` (native `<details>/<summary>`), `ItTabBar` (`Underline`/`Pill`/`Rail`).
  - **Actions & Controls (`controls_buttons.rs`, `controls_inputs.rs`):** `ItButton` (`.it-btn` + variants + `Sm`/`Default` + `loading` with `aria-busy` & `ItSpinner`), `ItIconButton` (**required non-optional `aria_label: String`**), `ItSegmented`, `ItSwitch` (`role="switch"`), `ItCheckbox`, `ItRadioCard`, `ItInput`, `ItTextarea`, `ItSelect` (custom `IconId::ChevronDown`), `ItSlider`, `ItSlideToConfirm`, `ItColorPicker`.
  - **Data & Media (`data.rs`):** `ItDataTable` (`aria-sort`, expandable child rows, `.it-num`), `ItBadge` + `ItStatusDot`, `ItProgressBar` (single & multi-segment), `ItChartFrame` (`data-it-chart="true"` wrapper), `ItLogConsole`.
  - **Feedback & Overlays (`overlays.rs`):** `ItModal` (`Sm`/`Md`/`Lg`/`Xl`, `Escape`, `aria-modal="true"`), `ItDrawer` (`Push`/`Overlay`, `Left`/`Right`), `ItInfoTip` & `ItPopover` (Single-Tooltip replacement, `position: fixed`, zero HTML `title`), `ItToast` (+ `ItToastStack`), `ItBanner`, `ItEmptyState`, `ItSpinner` (`Sm`/`Md`/`Lg`), `ItSkeleton`.
- **Compile-Time & API Guardrails:**
  - Zero `title` prop exists on any `It*` component (Single-Tooltip enforced by Rust's type system).
  - `ItIconButton` requires `aria_label: String` at compile time (Button Parity enforced by Rust's type system).
  - `ItButton` always emits `.it-btn` and sets `type: "button"`, `disabled`, and `aria-busy` consistently.
- **`ItAppearanceSettingsPanel` (`settings/`):**
  - 9-section single scroll stack (`max-width: 960px`):
    1. Header + live WCAG pill + inline Reset to App Defaults (non-blocking inline confirm).
    2. Optional Dual-Profile Switcher (`Standard` \| `KIT (31d)` + Swap Themes), rendered only when `defaults.supports_dual_profile == true`.
    3. Live `.it-preview-scope` strip: mini mock shell (topbar, KPI `.it-num`, buttons, badges, switch) + `360×72` 4-series SVG chart reflecting stroke/area/mono vibe tweaks.
    4. Appearance Mode (`Dark` \| `Light` \| `Follow Windows` with live OS polarity badge).
    5. Grouped Theme Grid (`Dark (10)`, `Light (6)`, `Custom (N)`), honoring `theme_label_overrides`, showing live palette strip + active check + polarity/in-use badges.
    6. Accent Swatch Picker (`Theme Default` + 11 polarity-aware swatches incl. `mint-frost` & `lime-spark`) + custom hex `<input type="color">` + hex `ItInput` + Clear + live 2-part WCAG AA/AAA meter & `< 4.5:1` `ItBanner` warning.
    7. Material, Glow, Corners, Density & UI Font Scale (`85..=135%`) 2-column card grid, labeling app defaults via `(App default)` pill.
    8. Chart & OLED Vibe Tweaks (`Multi-Color`/`Monochrome`, `Crisp`/`Bold`, `Off`/`Subtle`/`Vibrant`, `OLED Pure Black`).
    9. Custom Theme Studio (20-slot editor across 5 `ItDisclosure` groups, `Duplicate as Custom`, `Import JSON`, `Export JSON` with copy state, 2-step inline `Delete Custom`).

### 2.6 `idle-theme-check` Contract

- **Kind:** Library + CLI binary (`default = ["cli"]`, `cli = ["dep:clap"]`).
- **Dependencies:** `idle-theme-core` (`features = ["json"]`), `idle-theme-css`, `idle-theme-icons` (`features = ["serde"]`), `serde`, `serde_json`, `thiserror`, `toml`, `globset`, `walkdir`, `syn = { version = "2", features = ["full", "visit"] }`, `proc-macro2`, optional `clap`.
- **Config File Schema (`.idle-theme-check.toml` primary, `idle-theme-check.toml` fallback):**
  - `schema_version: u32` (must be `1`)
  - `app_id: String`
  - `legacy_stage: LegacyStage` (`"compat"` [alias `"a"`] = warn `IT009`; `"strict"` [alias `"b"`] = error `IT009`)
  - `scan_paths: Vec<String>`, `ignore_globs: Vec<String>`
  - `allow_var_prefixes: Vec<String>` (e.g. `["--burst-", "--elem-", "--ol-"]`)
  - `allow_vars: Vec<String>` (exact var allowlist, e.g. `["--status-cliff"]` for `idle-sim-craft`)
  - `allow_color_files`, `allow_layout_files`, `allow_svg_files`, `allow_unicode_patterns`, `allow_native_title_files`, `allow_external_url_files`, `allow_unsafe_files`
  - `[max_lines]`: `css` (`350`), `rs_main` (`150`), `rs_mod` (`120`), `rs` (`400`), `rs_test` (`600`).
- **Parser & Scanner Strategy (Minimizing False Positives):**
  - **CSS (`scan/css.rs`):** Zero-dep, comment/string-aware W3C-subset CSS tokenizer producing `(selector_stack, media_stack, property, value, line, col)`. Handles custom property declarations (`--foo: ...`), `var(--x)` references, `/* ... */` comments, quoted strings, and nested `@media` blocks cleanly without pulling `cssparser`/`selectors`. *(See §5 Item 2 for trade-off vs `cssparser`.)*
  - **Rust (`scan/rust.rs`):** `syn` AST visitor accurately separates production items from `#[cfg(test)]` modules/functions (eliminating false `IT011` hits on test `.unwrap()`/`.expect()`/`panic!()`), and inspects `rsx! { ... }` macro token streams directly via `proc-macro2` for `IT003`/`IT004`/`IT005`/`IT006`.
  - **Web/TS (`scan/web.rs`):** Comment/string-aware HTML/JS/TS tokenizer inspecting `<svg>`, `title=`, `.title =`, `createElement("button")`, `url(...)`, `<link>`, `<script src=...>`, and emoji/icon codepoints without triggering inside comments or non-UI data blobs.
- **Exact Lint Rule Table (`IT001`–`IT012`):**

| Rule | Severity | Detection Mechanism | False-Positive Mitigation | Allowlist Knob |
| :--- | :---: | :--- | :--- | :--- |
| **`IT001`** | `error` | CSS property values & Rust/TS UI strings containing `#rgb`/`#rrggbb`/`#rrggbbaa`, `rgb(a)?(`, `hsl(a)?(`, `oklch(`. | Ignores CSS comments, `color-mix(in oklch, var(--it-*) ...)`, and `--it-*` definitions in core/allowlisted files. | `allow_color_files` |
| **`IT002`** | `error` | CSS `margin*`/`padding*`/`gap`/`row-gap`/`column-gap`/`border-radius`/`font-size` with raw `px`/`rem` literals, and integer `z-index`. | Allows `0`, `0px`, `1px` borders, `999px` pill, `100%`, `var(--it-*)`, and `calc(... var(--it-*))`. | `allow_layout_files` |
| **`IT003`** | `error` | `<svg` in HTML/TS or `svg {` inside `rsx!` token streams. | Permits elements carrying `data-it-chart="true"` (or `data_it_chart: "true"` in RSX) and `idle-theme-icons`. | `allow_svg_files` |
| **`IT004`** | `error` | Exact Unicode codepoint set from `002` §4.1 inside UI string literals / RSX text / TS labels. | Ignores Rust/TS/CSS comments, `#[cfg(test)]` modules, and regex-matched `allow_unicode_patterns`. | `allow_unicode_patterns` |
| **`IT005`** | `error` | `title:` inside `rsx!`, `title=` on HTML tags, `.title =` assignments in JS/TS. | Skips `<title>` document tag and Rust/TS struct fields named `title` outside RSX/DOM calls. | `allow_native_title_files` |
| **`IT006`** | `error` | `button {` inside `rsx!` or `createElement("button")` in TS lacking `.it-btn`/`.it-icon-btn`/`.it-tab`/`.it-segmented-btn`; `.it-icon-btn` lacking `aria-label` / `aria_label`. | Scans exact braced `button { ... }` block (not arbitrary 8-line regex) and resolves `ItButton`/`ItIconButton` wrappers cleanly. | None |
| **`IT007`** | `error` | Every `var(--name)` checked against `DEFINED_IT_VARS`, `allow_vars`, and `allow_var_prefixes`; warns on undeclared `.it-*` selectors not in `DEFINED_IT_CLASSES`. | Allows local `--it-*` definitions and app-domain prefixes (`--series-`, `--burst-`, `--elem-`, `--ol-`, `--is-`). | `allow_vars`, `allow_var_prefixes` |
| **`IT008`** | `error` | `backdrop-filter` / `-webkit-backdrop-filter` (other than `none`) checked against `PLANE2_LEAF_SELECTORS` and disallowed if inside a nested/descendant Plane 1 rule. | Allows explicit `backdrop-filter: none;` reset rules anywhere. | None |
| **`IT009`** | `warn` (`compat`) / `error` (`strict`) | Unprefixed legacy vars (`--bg-*`, `--text-*`, `--accent-*`, `--status-*`, `--space-*`, `--radius-*`, `--shadow-*`, `--glass-*`, `--font-*`, `--ease-*`, `--z-*`). | Excludes `allow_vars` (e.g. `--status-cliff`) and `allow_var_prefixes`. | `legacy_stage`, `allow_vars` |
| **`IT010`** | `error` | `http://` or `https://` in CSS `@import`/`url(...)` and HTML `<link rel="stylesheet">`/`<script src=...>`. | Ignores comments, Rust doc links, and `http://localhost` / XML namespace URIs (`http://www.w3.org/2000/svg`). | `allow_external_url_files` |
| **`IT011`** | `error` | `syn` check for `unsafe`, `.unwrap()`, `.expect()`, `panic!()` outside `#[cfg(test)]`; non-UTF-8 / CRLF `\r\n`; committed `.cargo/config.toml` `[patch."https://github.com/IdleThought/idle-theme.git"]` pointing to local path. | Accurately skips `#[cfg(test)]` items and `tests/` files for unwrap/expect/panic; `allow_unsafe_files` for quarantined FFI. | `allow_unsafe_files` |
| **`IT012`** | `error` | Line count vs `[max_lines]` (`css`, `rs_main`, `rs_mod`, `rs`, `rs_test`). | Configurable per consumer (e.g., `idle-market` `rs = 900`). | `[max_lines]` |

- **Exporters:**
  - **`export-contract` (`contract.rs`):** Writes `ai/AI_UI_CONTRACT.md` (`<= 250` lines, version stamp, Top 10 Rules, density/icon/component/allowlist quick tables, verbatim `[IDLE-THEME PROPOSAL]` Stop-and-Propose Protocol) and `ai/manifest.json` (`BTreeMap` sorted keys, LF-only, programmatically computed WCAG 2.1 ratios across all 16 themes and 11 swatches, `allowlisted_domain_namespaces["idle-sim-craft"]` including `"--status-cliff"`).
  - **`export-ts` (`export_ts.rs`):** Writes deterministic `@generated` files into `--out <dir>` (`idle-theme.css`, `idle-theme-toast.css`, `tokens.ts`, `icons.ts` using `document.createElementNS("http://www.w3.org/2000/svg", ...)` with zero `innerHTML`, `theme_types.ts`, `theme_apply.ts`). Flags: `--check` (fails on drift), `--legacy-aliases` (includes `LEGACY_ALIAS_CSS` in `idle-theme.css`).

### 2.7 `xtask` & `.run/*.run.xml` Contract

- **`xtask` subcommands:**
  - `cargo xtask check`: Runs `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `idle-theme-check lint` on self, programmatic WCAG AA/AAA matrix across 16 themes × 11 swatches, UTF-8/LF/file-size/local-path hygiene scan, `cargo xtask verify-determinism`, and `--check` freshness on `ai/` + `ts/`.
  - `cargo xtask lint [--config <path>] [--path <dir>]`: Runs `idle-theme-check` in-process.
  - `cargo xtask export-contract [--check]`: Regenerates (or verifies) `ai/AI_UI_CONTRACT.md` and `ai/manifest.json`.
  - `cargo xtask export-ts --out <dir> [--check] [--legacy-aliases]`: Generates (or verifies) the 6-file TS/CSS bridge.
  - `cargo xtask verify-determinism`: Exports contract & TS bridge into two separate temp dirs under `target/determinism-{a,b}`, asserts byte-for-byte equality across every file, and compares against committed `ai/` and `ts/`.
  - `cargo xtask release-prep [--dry-run] <version>`: Runs `check`, checks clean tree, validates SemVer, prints annotated tag checklist (`vX.Y.Z`) and consumer `Cargo.toml` bump snippet. Never stages, commits, or pushes.
  - `cargo xtask bump <version>`: Updates `workspace.package.version` in root `Cargo.toml` and refreshes `ai/manifest.json`.

- **Committed IntelliJ Run Configurations (`.run/*.run.xml`):** All use `CargoCommandRunConfiguration`, `emulateTerminal="true"`, `backtrace="SHORT"`, `workingDirectory="$PROJECT_DIR$"`:

| File | Display Name | Exact Cargo Command | Env Vars | Runnable In |
| :--- | :--- | :--- | :--- | :---: |
| `.run/1_Run_Studio_Release.run.xml` | `1. Run Studio (Desktop - Release)` | `run --release -p idle-theme-studio` | None | Phase 3 |
| `.run/2_Run_Studio_Debug.run.xml` | `2. Run Studio (Desktop - Debug + Logs)` | `run -p idle-theme-studio` | `RUST_LOG=info,idle_theme_core=debug,idle_theme_css=debug,idle_theme_dioxus=debug,idle_theme_studio=debug` | Phase 3 |
| `.run/3_Check_Workspace_All.run.xml` | `3. Check: Workspace All (xtask check)` | `run -p xtask -- check` | None | Phase 2 |
| `.run/4_Test_Workspace_All.run.xml` | `4. Test: Workspace All` | `test --workspace` | None | Phase 2 |
| `.run/5_Check_Clippy_Workspace.run.xml` | `5. Check: Clippy (Workspace -D warnings)` | `clippy --workspace --all-targets -- -D warnings` | None | Phase 2 |
| `.run/6_Export_AI_Contract.run.xml` | `6. Export: AI Contract & Manifest` | `run -p xtask -- export-contract` | None | Phase 2 |
| `.run/7_Export_TS_Bridge.run.xml` | `7. Export: TS Bridge (idle-sync Preview)` | `run -p xtask -- export-ts --out target/ts-bridge` | None | Phase 2 |
| `.run/8_Release_Prep_DryRun.run.xml` | `8. Release: Prep Dry-Run` | `run -p xtask -- release-prep --dry-run` | None | Phase 2 |

---

## 3. Implementation Waves (M1 through M6)

Each wave ends at a clean, peer-reviewable gate. Do not start Wave `N+1` until Wave `N` passes all commands and review checks.

### Wave 1 (M1) — Workspace Bootstrap, Hygiene & `idle-theme-core`

- **Deliverables:** Root `Cargo.toml`, `clippy.toml`, `rustfmt.toml`, `.editorconfig`, `.gitignore`, `.cargo/config.toml`, and full `crates/idle-theme-core` (`lib.rs`, `error.rs`, `color.rs`, `wcag.rs`, `palette.rs`, `palettes_dark.rs`, `palettes_light.rs`, `swatches.rs`, `config.rs`, `resolve.rs`, `registry.rs`).
- **Required Tests & Fixtures:**
  - `core_parity_tests.rs`: Exact 16 × 20 hex parity against `002-tokens-density-guidelines.md` §2.2.1–2.2.2; `kit-violet-dark` display name == `"Royal Violet"` and `kit-violet-light` == `"Royal Violet Daylight"`; `"dark" -> "idle-midnight"` and `"light" -> "idle-daylight"`; all 11 swatches incl. `mint-frost` and `lime-spark`; all 8 `idle-resource` legacy swatch mappings; `size_of::<ResolvedTheme>() <= 256`; zero-alloc `as_rgb`/`as_rgba`/`as_bgra_premul`/`to_colorref`.
  - `wcag_tests.rs`: Every built-in theme passes `text_primary` AAA/AA and `text_muted` >= `4.5:1` on `bg_canvas`/`bg_surface`/`bg_elevated`; every swatch passes `>= 7.0:1` on `idle-midnight` and `idle-daylight` with auto-ink; exact `idle-midnight` `text_primary`/`bg_surface` == `14.81` (rounded 2 decimals) and `text_muted`/`bg_surface` == `6.01`.
  - `serde_compat_tests.rs`: Realistic JSON fixtures for all 4 apps (`idle-market` `series_price..signal`, `idle-resource` `series_cpu..pinned` + missing glass/glow/corners/density defaults, `idle-sync` `lime-spark` swatch, `idle-sim-craft` flat `"theme": "dark"` / `"light"` upgrading via `LegacyOrCanonicalTheme` with `cyan-pulse` default).
- **Verification Gate:**
  - `cargo test -p idle-theme-core --all-features`
  - `cargo clippy -p idle-theme-core --all-targets --all-features -- -D warnings`
  - `cargo tree -p idle-theme-core --edges normal` (strictly `serde` + `thiserror` only)
  - `git check-ignore -v docs/spec/000-ecosystem-audit.md docs/spec/000-ecosystem-inventory.json` (both ignored)
- **Peer-Review Gate:** Confirm 16×20 hex table accuracy, `WcagReport` numbers, serde fixtures, and `cargo tree` purity.

### Wave 2 (M2) — `idle-theme-icons` & `idle-theme-css`

- **Deliverables:** Full `crates/idle-theme-icons` (all 71 `IconId` variants across 36 semantic groups, typed `SvgPrimitive`, `render_svg`) and full `crates/idle-theme-css` (11 modular `<= 350`-line CSS files, `emit.rs`, `catalog.rs`).
- **Required Tests & Fixtures:**
  - `icon_tests.rs`: `ALL_ICONS.len() == 71`; unique slugs; round-trip `from_slug`; every primitive coordinate inside `[0, 24]` (respecting `[2, 22]` stroke-safe grid); `render_svg` uses `viewBox="0 0 24 24"`, `stroke-width="1.75"`, `round` cap/join, `currentColor`, never emits `<title>` or HTML `title`, proper `aria-hidden` vs `role="img" aria-label`.
  - `css_tests.rs`: Every `.css` file `<= 350` lines; zero raw `#hex`/`rgb(`/`rgba(`/`hsl(`/`oklch(` literals; zero `http://`/`https://` URLs; zero broad `!important` resets; `LEGACY_ALIAS_CSS` **does not contain `--status-cliff`**; `backdrop-filter` appears only in `PLANE2_LEAF_SELECTORS`; snapshot/determinism checks for `emit_theme_css` across `Root`, `PreviewScope`, `SeriesNamespace::Market`, `SeriesNamespace::Telemetry`, `Liquid`/`Subtle`/`Crisp`, and `prefers-reduced-transparency` / `prefers-reduced-motion`.
- **Verification Gate:**
  - `cargo test -p idle-theme-icons --all-features -p idle-theme-css`
  - `cargo clippy -p idle-theme-icons -p idle-theme-css --all-targets --all-features -- -D warnings`
  - `cargo tree -p idle-theme-icons --edges normal` (zero dependencies)
  - `cargo tree -p idle-theme-css --edges normal` (`idle-theme-core` only)
- **Peer-Review Gate:** Visually inspect SVG path quality specs, CSS token completeness, and confirm zero nested blur.

### Wave 3 (M3) — `idle-theme-dioxus` Core Primitives

- **Deliverables:** `crates/idle-theme-dioxus` (`provider.rs`, `icon.rs`, `shell.rs`, `containers.rs`, `controls_buttons.rs`, `controls_inputs.rs`, `data.rs`, `overlays.rs`).
- **Required Tests & Fixtures:**
  - `primitives_ssr_tests.rs` using `dioxus-ssr`: Renders every canonical component across all 5 categories; verifies `ItThemeProvider` `inject_base_css: true` vs `false`, `data-it-*` root attributes, `theme_label_overrides`, Single-Tooltip (zero `title=` attributes in emitted HTML), `ItIconButton` required `aria-label`, `ItButton` `.it-btn` + `aria-busy`, `ItSelect` custom chevron SVG, `ItDataTable` `aria-sort` + `.it-num`, `ItModal` `role="dialog" aria-modal="true"`, `ItDrawer` push vs overlay classes, `ItChartFrame` `data-it-chart="true"`, and `ItIcon` native SVG elements without `innerHTML`.
- **Verification Gate:**
  - `cargo test -p idle-theme-dioxus --all-features`
  - `cargo clippy -p idle-theme-dioxus --all-targets --all-features -- -D warnings`
  - `cargo tree -p idle-theme-dioxus --edges normal` (assert **zero** hits for `wry`, `tao`, `gtk`, `webkit2gtk`, `webview2`, `tokio`, `windows-sys`)
- **Peer-Review Gate:** Confirm component API ergonomics and headless Linux compile cleanliness.

### Wave 4 (M4) — `ItAppearanceSettingsPanel`

- **Deliverables:** `crates/idle-theme-dioxus/src/settings/{mod.rs, preview.rs, gallery.rs, controls.rs, studio_editor.rs}`.
- **Required Tests & Fixtures:**
  - `settings_panel_tests.rs` using `dioxus-ssr`: Verifies all 9 sections render; Dark (10) / Light (6) / Custom groups; 11 swatches incl. `mint-frost` and `lime-spark`; custom hex `< 4.5:1` renders WCAG warning `ItBanner` + `LOW` badge; dual-profile switcher shown only when `supports_dual_profile == true`; `AppThemeDefaults` `(App default)` pill follows `Liquid` (`idle-market`) vs `Crisp` (`idle-sync`/`idle-resource`/`idle-sim-craft`); `idle-sim-craft` shows `cyan-pulse` selected; `theme_label_overrides` updates `Royal Violet` display label without changing `kit-violet-dark` ID; live `.it-preview-scope` renders mini-shell + 4-series SVG; 20-slot editor disables mutations on built-in themes and displays 2-step delete confirmation for custom themes.
- **Verification Gate:**
  - `cargo test -p idle-theme-dioxus`
  - `cargo clippy -p idle-theme-dioxus --all-targets -- -D warnings`
- **Peer-Review Gate:** Review settings panel markup, accessibility landmarks, and `studio_editor.rs` state transitions.

### Wave 5 (M5) — `idle-theme-check` Linter (`IT001`–`IT012`) & Deterministic Exporters

- **Deliverables:** Full `crates/idle-theme-check`, `.idle-theme-check.toml`, initial generated `ai/AI_UI_CONTRACT.md`, `ai/manifest.json`, and `ts/` bridge files (6 files).
- **Required Tests & Fixtures:**
  - `lint_rules_tests.rs`: Positive and negative fixtures for **every** rule `IT001`–`IT012`, including realistic cross-app fixtures modeled on:
    - `idle-market`: `series_price`, `kit_report/html.rs` allowlist, nested blur catch (`IT008`), `button {` without `.it-btn` (`IT006`).
    - `idle-resource`: undefined `var(--shadow-md)` (`IT007`), `series_cpu`, `#[cfg(test)]` `.unwrap()` allowed vs production `.unwrap()` rejected (`IT011`).
    - `idle-sync`: `domain_layout.css` `--is-*` allowlist, `createElement("button")` parity (`IT006`), native `.title =` (`IT005`), emoji icons (`IT004`).
    - `idle-sim-craft`: `--status-cliff` allowed via `allow_vars` while rejected in `legacy_aliases.css`; `domain_nikke.css` color allowlist; `COEP` CDN URL rejection (`IT010`) with `server.rs` OAuth allowlist; broken `var(--accent-soft)` (`IT007` in `strict`).
  - `export_determinism_tests.rs`: Two separate temp-dir exports produce byte-for-byte identical SHA-256 hashes for `ai/` and `ts/`; `manifest.json` contains exact programmatically computed WCAG ratios for all 16 themes + `--status-cliff` under `allowlisted_domain_namespaces["idle-sim-craft"]`; `icons.ts` contains zero `innerHTML` and uses `createElementNS`.
- **Verification Gate:**
  - `cargo test -p idle-theme-check --all-features`
  - `cargo clippy -p idle-theme-check --all-targets --all-features -- -D warnings`
  - `cargo run -p idle-theme-check -- lint --config .idle-theme-check.toml`
  - `cargo run -p idle-theme-check -- export-contract --check`
  - `cargo run -p idle-theme-check -- export-ts --out ts --check`
- **Peer-Review Gate:** Inspect generated `ai/AI_UI_CONTRACT.md` (`<= 250` lines), `ai/manifest.json`, and `ts/icons.ts` for accuracy and readability.

### Wave 6 (M6) — `xtask`, `.run/*.run.xml`, `README.md` & Final Verification Gate

- **Deliverables:** Full `xtask/`, all 8 `.run/*.run.xml` files, and `README.md` (with public HTTPS tag consumption snippet, local `[patch]` recipe, and Phase 3 Studio link).
- **Required Tests & Checks:**
  - Full `cargo xtask check` (runs workspace tests, strict Clippy, self-lint, WCAG matrix, UTF-8/LF/file-size/local-path hygiene, `verify-determinism`, and `ai/` + `ts/` `--check`).
  - `cargo xtask release-prep --dry-run 0.1.0` completes cleanly without running any mutating git commands.
  - XML well-formedness check on all 8 `.run/*.run.xml` files.
- **Verification Gate:**
  - `cargo xtask check`
  - `cargo test --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo xtask release-prep --dry-run 0.1.0`
- **Peer-Review Gate:** Confirm all §4 Acceptance Gates pass and repo is ready for Phase 3 (`002-studio-ui-plan.md`).

---

## 4. Verification & Acceptance Gates

| Gate | Requirement | Exact Verification Command (PowerShell / Cargo) | Pass Criterion |
| :--- | :--- | :--- | :--- |
| **G1. MSRV & Edition** | Edition `2024`, Resolver `3`, `rust-version = "1.95"` | `rustc --version; cargo check --workspace --all-targets` *(plus `cargo +1.95 check --workspace` when toolchain `1.95` is installed)* | Zero errors on local stable and `1.95` metadata declared on workspace |
| **G2. Safety & Clippy** | `#![forbid(unsafe_code)]`, zero prod `.unwrap()`/`.expect()`/`panic!()`, strict Clippy | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Exit `0`, zero warnings |
| **G3. Zero Node / Zero CDN** | No `package.json`/`node_modules`, no external font/CSS URLs | `Get-ChildItem -Recurse -Include package.json,pnpm-lock.yaml` + `cargo xtask lint` (`IT010`) | Zero Node manifests, zero `IT010` violations |
| **G4. Determinism** | Byte-for-byte reproducible `ai/` and `ts/` exports | `cargo xtask verify-determinism` | Double-run SHA-256 identical; matches committed `ai/` and `ts/` |
| **G5. Dependency Purity** | No WebView/GUI/OS/Tokio leaks into core/CSS/icons/dioxus | `cargo tree -p idle-theme-core --edges normal; cargo tree -p idle-theme-icons --edges normal; cargo tree -p idle-theme-css --edges normal; cargo tree -p idle-theme-dioxus --edges normal` | `core`: `serde` + `thiserror`; `icons`: empty; `css`: `core`; `dioxus`: zero `wry`/`tao`/`gtk`/`webkit2gtk`/`webview2`/`tokio`/`windows-sys` |
| **G6. Tray Footprint** | `idle-resource --tray-only` stays far below `18 MiB` RAM cap | `cargo test -p idle-theme-core size_of_and_zero_alloc` | `size_of::<ResolvedTheme>() <= 256` bytes, static `.rdata` palette tables (`960 B` themes + `66 B` swatches), zero heap allocs on RGB/RGBA/BGRA pixel loop (`< 32 KiB` projected WS) |
| **G7. Hygiene & Privacy** | UTF-8 (no BOM), LF-only, `IT012` line caps, zero local paths/usernames, `000-ecosystem-*` ignored | `cargo xtask check; git check-ignore docs/spec/000-ecosystem-audit.md docs/spec/000-ecosystem-inventory.json` | Zero BOM/CRLF, zero line-cap violations, zero local Windows paths or OS usernames, both audit files ignored |
| **G8. Full Test Suite** | Unit, SSR, lint-fixture, and export tests green | `cargo test --workspace --all-features` | Exit `0`, all tests passing |

---

## 5. Pre-Wave-1 Confirmation Checklist (Implementation Subtleties)

Please confirm these 5 minor engineering choices before Wave 1 begins:

1. **`idle-theme-studio` during Phase 2:** **Deferred workspace member** (recommended — keeps desktop/WebView deps out of Phase 2 `Cargo.lock` and proves headless Linux safety) vs minimal stub crate.
2. **`idle-theme-check` CSS parser:** **Zero-dep W3C-subset CSS tokenizer + `syn`/`proc-macro2`** (recommended — minimal compile time, full control over `color-mix`/selector-stack/exact line spans, zero external CSS parser churn) vs adding `cssparser` (`MPL-2.0`).
3. **`idle-theme-core` `json` feature default:** **`default = []` + opt-in `json = ["dep:serde_json"]`** (recommended — strictly satisfies Wave 1 `cargo tree` purity showing `serde` + `thiserror` only) vs `default = ["json"]`.
4. **`ts/` bridge directory tracking:** **Commit generated `ts/` artifacts inside `idle-theme` and enforce via `verify-determinism`** (recommended — lets reviewers inspect TS changes directly in PR diffs before `idle-sync` pulls them) vs generating only into `target/ts-bridge` on demand.
5. **Linter config naming & stage values:** **`.idle-theme-check.toml` primary (with `idle-theme-check.toml` fallback)** and **`legacy_stage = "compat" | "strict"` (with serde aliases `"a" | "b"`)** (recommended — clear self-documenting config matching both spec revisions).
