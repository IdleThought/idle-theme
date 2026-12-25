# 002 — Tokens, Density Guidelines & AI Guardrails Specification (`idle-theme`)

- **Phase:** Phase 1 — Architecture, Token/Density Guidelines, and Canonical Component & Icon Specification
- **Status:** Finalized (Phase 1 Review Decisions Locked; Ready for Phase 2 Execution)
- **Evidence Base:** `docs/spec/000-ecosystem-audit.md` and `docs/spec/000-ecosystem-inventory.json` *(local-only audit artifacts; gitignored from the public repository)*
- **Companion Specs:** [001-architecture.md](./001-architecture.md) · [003-component-icon-catalog.md](./003-component-icon-catalog.md)

---

## 1. CSS Custom Property Naming Strategy (`--it-*`)

### 1.1 Canonical Namespace Rules

- **All design tokens emitted by `idle-theme` MUST use the `--it-*` prefix** (`idle-theme`).
- **All canonical component classes MUST use the `.it-*` prefix** (`.it-btn`, `.it-card`, `.it-topbar`, etc.).
- **All runtime modifier attributes MUST use `data-it-*`** (`data-it-theme`, `data-it-kind`, `data-it-glass`, `data-it-glow`, `data-it-corners`, `data-it-density`).
- **Uniform Color Interpolation:** All derived translucent/tint tokens MUST use **`color-mix(in oklch, ...)`** (resolving Phase 0's `idle-market` mix of `in oklch` and `in srgb`, and replacing `idle-sim-craft`'s raw `rgba()` literals).
- **Dual Preview Scoping:** All derived tokens and `[data-it-*]` modifier rules MUST be declared on **`:root, .it-preview-scope`** so cross-polarity mini-previews inside `ItAppearanceSettingsPanel` and `idle-theme-studio` recompute every surface, border, sheen, and soft status tint locally without leaking onto `:root`.
- **Zero `!important` Resets:** Base token/component rules MUST avoid broad element selectors with `!important`, preserving compatibility with `idle-sim-craft`'s third-party Level Infinite OAuth popup (`/auth/blablalink-popup`).

### 1.2 Temporary Legacy Deprecation Alias Layer (`LEGACY_ALIAS_CSS`)

During Phase 4 migration, consuming apps bind heavily to unprefixed `:root` variables (`--bg-*`, `--text-*`, `--accent-*`, `--status-*`, `--space-*`, `--radius-*`, `--shadow-*`). To avoid an all-at-once big-bang rewrite, `idle-theme-css` ships an opt-in `LEGACY_ALIAS_CSS` stylesheet (and `EmitOptions::emit_legacy_aliases: bool`):

| Legacy Unprefixed Variable | Canonical `--it-*` Target | Migration Notes |
| :--- | :--- | :--- |
| `--bg-canvas`, `--bg-surface`, `--bg-elevated`, `--bg-inset`, `--bg-hover`, `--bg-active`, `--bg-popover`, `--bg-scrim` | `--it-bg-canvas`, `--it-bg-surface`, `--it-bg-elevated`, `--it-bg-inset`, `--it-bg-hover`, `--it-bg-active`, `--it-bg-popover`, `--it-bg-scrim` | `idle-sim-craft`'s `--bg-input` maps to `--it-bg-inset`; `--bg-overlay` maps to `--it-bg-scrim`. |
| `--border-subtle`, `--border-default`, `--border-strong` | `--it-border-subtle`, `--it-border-default`, `--it-border-strong` | Direct 1:1 alias. |
| `--text-primary`, `--text-secondary`, `--text-muted`, `--text-on-accent` | `--it-text-primary`, `--it-text-secondary`, `--it-text-muted`, `--it-accent-ink` | Fixes `idle-sim-craft` static `--text-on-accent` via live contrast-picked `--it-accent-ink`. |
| `--accent-primary`, `--accent-secondary`, `--accent-soft`, `--accent-hover`, `--accent-border`, `--accent-ink`, `--accent-secondary-soft` | `--it-accent-primary`, `--it-accent-secondary`, `--it-accent-soft`, `--it-accent-hover`, `--it-accent-border`, `--it-accent-ink`, `--it-accent-secondary-soft` | Resolves `idle-sim-craft`'s broken `var(--accent-soft)` typo in `.topbar-console-btn.active`. |
| `--status-safe`, `--status-warn`, `--status-danger`, `--status-{safe,warn,danger}-soft`, `--status-{safe,warn,danger}-ink` | `--it-status-safe`, `--it-status-warn`, `--it-status-danger`, `--it-status-{safe,warn,danger}-soft`, `--it-status-{safe,warn,danger}-ink` | `--status-info` maps to `--it-status-info`. `--status-cliff` is explicitly **excluded** from `LEGACY_ALIAS_CSS` and lives under `idle-sim-craft`'s allowlisted `domain_nikke.css` (see §1.3). |
| `--font-sans`, `--font-mono`, `--text-{xs,sm,base,md,lg,xl}` | `--it-font-sans`, `--it-font-mono`, `--it-text-{xs,sm,base,md,lg,xl}` | Direct 1:1 alias. |
| `--space-1..6`, `--radius-{xs,sm,md,lg,pill}` | `--it-space-1..6`, `--it-radius-{xs,sm,md,lg,pill}` | Direct 1:1 alias. |
| `--card-pad`, `--card-gap`, `--page-gap`, `--table-cell-y` | `--it-card-pad`, `--it-card-gap`, `--it-page-gap`, `--it-table-cell-y` | Direct 1:1 alias. |
| `--glass-*`, `--ambient-glow-*`, `--shadow-{card,popover,modal}` | `--it-glass-*`, `--it-ambient-glow-*`, `--it-shadow-{card,popover,modal}` | Fixes `idle-resource`'s undefined `--shadow-md` by aliasing `--shadow-md: var(--it-shadow-popover)`. |
| `--ease-{fast,med,swap}`, `--z-{sidebar,topbar,modal,popover,shutdown}` | `--it-ease-{fast,med,swap}`, `--it-z-{sidebar,topbar,modal,popover,shutdown}` | Direct 1:1 alias. |
| `--chart-stroke-width`, `--chart-area-opacity`, `--scrollbar-thumb*` | `--it-chart-stroke-width`, `--it-chart-area-opacity`, `--it-scrollbar-thumb*` | Direct 1:1 alias. |

**Three-Stage Sunset Schedule:**
1. **Stage A (Phase 4 PR #1 per app):** Enable `legacy-aliases` feature (`emit_legacy_aliases: true`). App builds cleanly with zero visual regressions while migrating screens incrementally to `.it-*` and `--it-*`.
2. **Stage B (Phase 4 PR #2 per app):** Replace remaining unprefixed variable references in app CSS/RSX/TS, disable `legacy-aliases`, and promote `idle-theme-check` rule **`IT009` (legacy unprefixed var)** from `warn` to `error`.
3. **Stage C (`idle-theme v1.0.0`):** Remove `LEGACY_ALIAS_CSS` and the `legacy-aliases` Cargo feature once all 4 apps pass Stage B.

### 1.3 Allowlisted Domain Extension Namespaces

App-specific semantic variables that do **not** generalize across all 4 apps remain owned by their consuming app inside dedicated domain namespaces explicitly allowlisted in that app's `idle-theme-check.toml`:

| Consuming App | Allowlisted Namespace / Variables | Mapping / Owner File | Guardrail Scope |
| :--- | :--- | :--- | :--- |
| **`idle-market`** | 8 market series: `--series-price`, `--series-vwap`, `--series-bull`, `--series-spy`, `--series-shadow`, `--series-volume`, `--series-bear`, `--series-signal` + 8 `--series-*-fill` derived fills + standalone print `KIT_REPORT_CSS` | Emitted via `SeriesNamespace::Market` mapping `--it-series-1..8` → `--series-*` (zero raw hex). `kit_report/html.rs` allowlisted as standalone print HTML. | Domain CSS/charts may read `--series-*`; raw `#hex` remains banned everywhere except `kit_report/html.rs`. |
| **`idle-resource`** | 8 telemetry series: `--series-cpu`, `--series-ram`, `--series-gpu`, `--series-net-down`, `--series-net-up`, `--series-disk`, `--series-temp`, `--series-pinned` + 8 `--series-*-fill` + tray pixel contrast halos | Emitted via `SeriesNamespace::Telemetry` mapping `--it-series-1..8` → `--series-*` (zero raw hex). Pure-Rust tray contrast halos (`tray/renderer/draw.rs`) allowlisted as non-CSS pixel backing. | Zero raw `#hex` in app CSS/RSX; tray halos must source foreground ink/accent from `ResolvedTheme`. |
| **`idle-sim-craft`** | 20 NIKKE domain vars: `--status-cliff`, `--burst-1`, `--burst-1-bg`, `--burst-2`, `--burst-2-bg`, `--burst-3`, `--burst-3-bg`, `--elem-fire`, `--elem-water`, `--elem-wind`, `--elem-electric`, `--elem-iron`, `--ol-standard-bg`, `--ol-standard-text`, `--ol-blue-bg`, `--ol-blue-border`, `--ol-blue-text`, `--ol-black-bg`, `--ol-black-border`, `--ol-black-text` + Level Infinite OAuth popup | Owned by `idle-sim-craft`'s `assets/styles/domain_nikke.css` (split into `:root` dark / `[data-it-kind="light"]` light). `/auth/blablalink-popup` (`server.rs`) allowlisted for third-party OAuth SDK stylesheet. | Allowlisted in `.idle-theme-check.toml` under `allow_vars = ["--status-cliff"]`, `allow_color_files = ["assets/styles/domain_nikke.css"]`, and `allow_external_url_files = ["crates/idle-sim-craft-app/src/server.rs"]`. |
| **`idle-sync`** | 6 Rust-coupled layout vars: `--is-chrome-height` (`44px`), `--is-pairing-banner-height` (`44px`), `--is-waiting-strip-height` (`40px`), `--is-browse-strip-height` (`40px`), `--is-slideover-width` (`340px`), `--is-settings-rail-width` (`220px`) + injected YouTube DOM pill `.idlesync-q-pill` | Owned by `idle-sync/apps/idle-sync-desktop/ui/src/domain_layout.css` (mirrored 1:1 with `apps/idle-sync-desktop/src/webview_bounds.rs:10-25`). External-origin `youtube_browse_bridge.js` pill allowlisted because YouTube DOM cannot read shell `:root`. | During Phase 4, add an `idle-sync` unit test asserting `domain_layout.css` px constants equal `webview_bounds.rs` constants verbatim. |

---

## 2. Complete Canonical Token Tables

### 2.1 Color Semantics, Derived Surfaces, Focus, Glass & Boot Canvas Tokens

| Token | Group | Source / Derivation Formula | Purpose |
| :--- | :--- | :--- | :--- |
| `color-scheme` | Root | `dark` or `light` (from `ThemeKind`) | Native form controls, scrollbars, selection tint. |
| `--it-bg-canvas` | Surface | Palette slot `bg_canvas` (forced `#000000` when `oled_pure_black && kind == Dark`) | Plane 0 application backdrop. |
| `--it-bg-surface` | Surface | Palette slot `bg_surface` | Plane 1 solid card / panel surface. |
| `--it-bg-elevated` | Surface | Palette slot `bg_elevated` | Modals, popovers, dropdown menus, elevated tiles. |
| `--it-bg-inset` | Surface | `color-mix(in oklch, var(--it-text-primary) 4%, transparent)` | Recessed inputs, KPI inner tiles, table stripes. |
| `--it-bg-hover` | Surface | `color-mix(in oklch, var(--it-text-primary) 7%, var(--it-bg-surface))` | Interactive hover surface shift. |
| `--it-bg-active` | Surface | `color-mix(in oklch, var(--it-accent-primary) 16%, var(--it-bg-surface))` | Active nav item, selected row/card tint. |
| `--it-bg-popover` | Surface | `color-mix(in oklch, var(--it-bg-elevated) 96%, var(--it-bg-canvas))` | Crisp popover surface backing. |
| `--it-bg-scrim` | Overlay | `color-mix(in oklch, var(--it-bg-canvas) 78%, transparent)` | Modal / drawer backdrop scrim. |
| `--it-border-subtle` | Border | `color-mix(in oklch, var(--it-border-default) 48%, transparent)` | Quiet hairlines, dividers, table row separators. |
| `--it-border-default` | Border | Palette slot `border_default` | Default card / surface border. |
| `--it-border-strong` | Border | `color-mix(in oklch, var(--it-text-secondary) 58%, var(--it-border-default))` | Interactive controls & focusable frames (`>= 3:1` WCAG 1.4.11). |
| `--it-text-primary` | Text | Palette slot `text_primary` | Headings, body copy, key values (`>= 7:1` AAA target). |
| `--it-text-secondary` | Text | Palette slot `text_secondary` | Labels, metadata, nav items (`>= 4.5:1` AA). |
| `--it-text-muted` | Text | Palette slot `text_muted` | Hints, timestamps, captions (`>= 4.5:1` AA across all 16 themes). |
| `--it-accent-primary` | Accent | Palette slot `accent_primary` (overridden by polarity-matched swatch or `accent_override`) | Primary actions, active indicators, focus rings. |
| `--it-accent-secondary` | Accent | Palette slot `accent_secondary` | Secondary accents, ambient glow pair, comparison series. |
| `--it-accent-hover` | Accent | `color-mix(in oklch, var(--it-accent-primary) 86%, var(--it-text-primary))` | Primary button hover fill. |
| `--it-accent-soft` | Accent | `color-mix(in oklch, var(--it-accent-primary) 14%, transparent)` | Soft pill/badge/active tint. |
| `--it-accent-border` | Accent | `color-mix(in oklch, var(--it-accent-primary) 46%, transparent)` | Accent-tinted hairline border. |
| `--it-accent-secondary-soft` | Accent | `color-mix(in oklch, var(--it-accent-secondary) 14%, transparent)` | Secondary badge/highlight tint. |
| `--it-accent-ink` | Auto-Ink | `accent_ink_for_color(accent_primary)` (`#120d24` vs `#ffffff`) | Guaranteed highest-contrast text on solid accent fills. |
| `--it-status-safe` | Status | Palette slot `status_safe` | Healthy, connected, profit, pass. |
| `--it-status-warn` | Status | Palette slot `status_warn` | Warning, degraded, pending. |
| `--it-status-danger` | Status | Palette slot `status_danger` | Error, halted, loss, destructive action. |
| `--it-status-info` | Status | `var(--it-accent-secondary)` | Informational callouts/badges (decouples `idle-sim-craft` `--status-info`). |
| `--it-status-{safe,warn,danger,info}-soft` | Status | `color-mix(in oklch, var(--it-status-*) 14%, transparent)` (`13%` for `safe`) | Tonal banner/pill backgrounds. |
| `--it-status-{safe,warn,danger}-ink` | Auto-Ink | `accent_ink_for_color(status_*)` (`#120d24` vs `#ffffff`) | Text on solid status buttons/badges. |
| `--it-focus-ring` | Focus | `0 0 0 2px color-mix(in oklch, var(--it-accent-primary) 65%, transparent)` | Unified `:focus-visible` ring across every interactive control. |
| `--it-ambient-glow-primary` | Glass P0 | `color-mix(in oklch, var(--it-accent-primary) 20%, transparent)` (`32%` in `vivid`) | Top-right ambient canvas radial bloom. |
| `--it-ambient-glow-secondary` | Glass P0 | `color-mix(in oklch, var(--it-accent-secondary) 14%, transparent)` (`22%` in `vivid`) | Bottom-left ambient canvas radial bloom. |
| `--it-ambient-glow-opacity` | Glass P0 | `0` (`off`) / `1` (`subtle` \| `vivid`) | MUST be read by shell canvas `::before` pseudo-element (fixes `idle-sync` unwired bug!). |
| `--it-glass-surface` | Glass P1 | `liquid`: `72%` · `subtle`: `86%` · `crisp`: `100%` of `--it-bg-surface` | Plane 1 data card fill (zero `backdrop-filter`). |
| `--it-glass-surface-elevated` | Glass P1 | `liquid`: `78%` · `subtle`: `90%` · `crisp`: `100%` of `--it-bg-elevated` | Plane 1 elevated tile fill (zero `backdrop-filter`). |
| `--it-glass-recessed` | Glass P1 | `liquid`: `62% canvas / 38% surface` · `subtle`: `74%` · `crisp`: `var(--it-bg-canvas)` | Plane 1 recessed well / input fill. |
| `--it-glass-chrome` | Glass P2 | `liquid`: `62%` · `subtle`: `80%` · `crisp`: `100%` of `--it-bg-surface` | Plane 2 leaf floating chrome (topbar/sidebar `::before`). |
| `--it-glass-popover` | Glass P2 | `liquid`: `76%` · `subtle`: `88%` · `crisp`: `100%` of `--it-bg-elevated` | Plane 2 leaf floating popover/tooltip fill. |
| `--it-glass-rim-highlight` | Glass Rim | `liquid`: `22%` · `subtle`: `12%` · `crisp`: `transparent` of `--it-text-primary` | Top inner specular hairline. |
| `--it-glass-rim-accent` | Glass Rim | `color-mix(in oklch, var(--it-accent-primary) 40%, transparent)` | Highlighted card inner rim. |
| `--it-glass-sheen` | Glass Rim | `liquid`: `8%→0%` vertical · `subtle`: `3%→0%` · `crisp`: `none` | Subtle top edge specular wash. |
| `--it-glass-blur` | Glass P2 | `liquid`: `20px` · `subtle`: `12px` · `crisp`: `0px` | Applied strictly on Plane 2 leaf pseudo-elements. |
| `--it-glass-saturate` | Glass P2 | `liquid`: `180%` · `subtle`: `145%` · `crisp`: `100%` | Paired with `--it-glass-blur`. |
| `--it-series-1..8` | Chart | Palette slots `series_1..8` (mono mode: accent/muted ramps) | Canonical 8-slot data-viz palette. |
| `--it-series-1..8-fill` | Chart | `color-mix(in oklch, var(--it-series-N) var(--it-chart-area-opacity), transparent)` | Area fills driven by `VibeTweaks.area_fill`. |
| `--it-chart-stroke-width` | Chart | `1.5px` (`Crisp`) / `2.5px` (`Bold`) | SVG stroke width from `VibeTweaks.line_stroke`. |
| `--it-chart-area-opacity` | Chart | `0%` (`Off`) / `16%` (`Subtle`) / `28%` (`Vibrant`) | SVG area fill opacity from `VibeTweaks.area_fill`. |
| `--it-scrollbar-size` | Scrollbar | `8px` (`6px` in Compact) | Transparent track, pill thumb. |
| `--it-scrollbar-thumb` / `-hover` | Scrollbar | `color-mix(in oklch, var(--it-text-muted) 35%/60%, transparent)` | Cross-browser WebView2/Chromium/Firefox (`scrollbar-width: thin`). |
| *Rust API:* `canvas_rgba()` | Boot | `ResolvedTheme::canvas_rgba() -> [u8; 4]` (alpha `255`) | Native window background pre-mount (eliminates `idle-sim-craft` dark boot flash) + tray backing. |

---

### 2.2 Complete 18-Theme Reconciliation Matrix

All **18 unique theme IDs** from `000-ecosystem-inventory.json` are explicitly accounted for below:

| # | Audited Theme ID | Polarity | Present In | Canonical Disposition | Canonical Display Name |
| :-: | :--- | :---: | :--- | :--- | :--- |
| 1 | `idle-midnight` | Dark | `market`, `sync`, `resource` | **Canonical #1 (Default Dark)** — adopt hardened hexes (`resource` drifted) | `Idle Midnight` |
| 2 | `obsidian-emerald` | Dark | `market`, `sync` | **Canonical #2** | `Obsidian Emerald` |
| 3 | `midnight-cobalt` | Dark | `market`, `sync` | **Canonical #3** | `Midnight Cobalt` |
| 4 | `aurora-rose` | Dark | `market`, `sync` | **Canonical #4** | `Aurora Rose` |
| 5 | `kit-violet-dark` | Dark | `market`, `sync` | **Canonical #5 (Locked)** — ID `kit-violet-dark` unchanged for persistence compatibility; global display name locked to `Royal Violet` (optional app-level display-label override permitted in `idle-market`, e.g., `"KIT Violet (31d Compliance)"`) | `Royal Violet` |
| 6 | `oled-stealth` | Dark | `market`, `sync`, `resource` | **Canonical #6** — adopt hardened hexes (`resource` drifted) | `OLED Stealth` |
| 7 | `tokyo-night` | Dark | `market`, `sync`, `resource` | **Canonical #7** — adopt hardened hexes (`resource` drifted) | `Tokyo Night` |
| 8 | `catppuccin-mocha` | Dark | `market`, `sync`, `resource` | **Canonical #8** — adopt hardened hexes (`resource` drifted) | `Catppuccin Mocha` |
| 9 | `nord-frost` | Dark | `market`, `sync`, `resource` | **Canonical #9** — adopt hardened hexes (`resource` drifted) | `Nord Frost` |
| 10 | `amber-terminal` | Dark | `market`, `sync`, `resource` | **Canonical #10** — adopt hardened hexes (`resource` drifted) | `Amber Terminal` |
| 11 | `idle-daylight` | Light | `market`, `sync`, `resource` | **Canonical #11 (Default Light)** — adopt hardened hexes (`resource` drifted) | `Idle Daylight` |
| 12 | `frosted-quartz` | Light | `market`, `sync` | **Canonical #12** | `Frosted Quartz` |
| 13 | `kit-violet-light` | Light | `market`, `sync` | **Canonical #13 (Locked)** — ID `kit-violet-light` unchanged for persistence compatibility; global display name locked to `Royal Violet Daylight` (optional app-level display-label override permitted in `idle-market`) | `Royal Violet Daylight` |
| 14 | `catppuccin-latte` | Light | `market`, `sync`, `resource` | **Canonical #14** — adopt hardened hexes (`resource` drifted) | `Catppuccin Latte` |
| 15 | `warm-paper` | Light | `market`, `sync`, `resource` | **Canonical #15** — adopt hardened hexes (`resource` drifted) | `Warm Paper` |
| 16 | `nord-snow` | Light | `market`, `sync`, `resource` | **Canonical #16** — adopt hardened hexes (`resource` drifted) | `Nord Snow` |
| 17 | `dark` | Dark | `sim-craft` only | **Mapped Alias → `idle-midnight`** (see evaluation §2.2.4; fails AA on `text_muted` as-is) | *(Alias of `Idle Midnight`)* |
| 18 | `light` | Light | `sim-craft` only | **Mapped Alias → `idle-daylight`** (see evaluation §2.2.4; fails AA on `accent_primary` & `status_safe` as-is) | *(Alias of `Idle Daylight`)* |

#### 2.2.1 Canonical 10 Dark Themes × 20 Slots (100% Verified `idle-market` / `idle-sync` Parity)

| Slot | `idle-midnight` | `obsidian-emerald` | `midnight-cobalt` | `aurora-rose` | `kit-violet-dark` | `oled-stealth` | `tokyo-night` | `catppuccin-mocha` | `nord-frost` | `amber-terminal` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `bg_canvas` | `#0d1117` | `#080b10` | `#090d16` | `#0d0a12` | `#0d0f16` | `#000000` | `#1a1b26` | `#1e1e2e` | `#242933` | `#120f0a` |
| `bg_surface` | `#141a24` | `#0f151e` | `#101726` | `#16111f` | `#141824` | `#0a0c10` | `#24283b` | `#26263a` | `#2e3440` | `#1b160f` |
| `bg_elevated` | `#1c2433` | `#17202d` | `#182236` | `#20182c` | `#1b2030` | `#141820` | `#2a2f45` | `#2d2e42` | `#343b4a` | `#261f15` |
| `border_default` | `#2a3447` | `#334155` | `#364563` | `#47395c` | `#3d4866` | `#222834` | `#3b4261` | `#45475a` | `#4c566a` | `#3f3322` |
| `text_primary` | `#e6edf7` | `#f1f5f9` | `#f0f5fc` | `#f7f1f6` | `#f3f5fa` | `#f1f5f9` | `#c0caf5` | `#cdd6f4` | `#eceff4` | `#f7e7c4` |
| `text_secondary` | `#9fb0c7` | `#b6c4d6` | `#b4c2d9` | `#cab9c9` | `#b6bfce` | `#a1aec2` | `#9aa5ce` | `#a6adc8` | `#d8dee9` | `#c9b287` |
| `text_muted` | `#8899b0` | `#8b9bb0` | `#8c9db8` | `#a18fa6` | `#8e98ad` | `#8592a6` | `#9ba6c9` | `#9da3bc` | `#aebace` | `#a69370` |
| `accent_primary` | `#2dd4bf` | `#34d399` | `#6cb4ff` | `#f98ca5` | `#c4b5fd` | `#2dd4bf` | `#8cb4ff` | `#98bfff` | `#96d0e2` | `#ffb000` |
| `accent_secondary` | `#38bdf8` | `#2dd4bf` | `#7dd3fc` | `#f0abfc` | `#b49bf8` | `#60a5fa` | `#c7aaff` | `#d2b0ff` | `#abc9ea` | `#f59e0b` |
| `status_safe` | `#34d399` | `#34d399` | `#34d399` | `#34d399` | `#34d399` | `#4ade80` | `#a6d872` | `#a6e3a1` | `#b4d49b` | `#84cc16` |
| `status_warn` | `#fbbf24` | `#fbbf24` | `#fbbf24` | `#fbbf24` | `#fbbf24` | `#facc15` | `#ebbd75` | `#f9e2af` | `#f2d596` | `#ffb000` |
| `status_danger` | `#f87171` | `#f87171` | `#f87171` | `#fb7185` | `#f87171` | `#fb7185` | `#ff99ab` | `#fa9bb5` | `#ffa8b0` | `#ff7875` |
| `series_1` | `#2dd4bf` | `#34d399` | `#6cb4ff` | `#f98ca5` | `#c4b5fd` | `#2dd4bf` | `#8cb4ff` | `#98bfff` | `#96d0e2` | `#ffb000` |
| `series_2` | `#38bdf8` | `#2dd4bf` | `#7dd3fc` | `#f0abfc` | `#e879f9` | `#c084fc` | `#c7aaff` | `#d2b0ff` | `#b48ead` | `#e879f9` |
| `series_3` | `#34d399` | `#34d399` | `#34d399` | `#34d399` | `#34d399` | `#4ade80` | `#a6d872` | `#a6e3a1` | `#b4d49b` | `#84cc16` |
| `series_4` | `#22d3ee` | `#38bdf8` | `#22d3ee` | `#38bdf8` | `#38bdf8` | `#60a5fa` | `#7dcfff` | `#89dceb` | `#8fbcbb` | `#38bdf8` |
| `series_5` | `#f472b6` | `#f472b6` | `#f472b6` | `#c4b5fd` | `#f472b6` | `#f472b6` | `#f7768e` | `#f5c2e7` | `#81a1c1` | `#fb7185` |
| `series_6` | `#fb923c` | `#fb923c` | `#fb923c` | `#fb923c` | `#fb923c` | `#fb923c` | `#ff9e64` | `#fab387` | `#d08770` | `#f97316` |
| `series_7` | `#f87171` | `#f87171` | `#f87171` | `#fb7185` | `#f87171` | `#fb7185` | `#db4b4b` | `#fa9bb5` | `#bf616a` | `#ef4444` |
| `series_8` | `#fde047` | `#fde047` | `#fde047` | `#fde047` | `#fde047` | `#facc15` | `#e0af68` | `#f9e2af` | `#ebcb8b` | `#fde047` |

#### 2.2.2 Canonical 6 Light Themes × 20 Slots (100% Verified `idle-market` / `idle-sync` Parity)

| Slot | `idle-daylight` | `frosted-quartz` | `kit-violet-light` | `catppuccin-latte` | `warm-paper` | `nord-snow` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `bg_canvas` | `#f4f6fa` | `#f5f7fb` | `#f8f9fc` | `#eff1f5` | `#f7f3eb` | `#eceff4` |
| `bg_surface` | `#ffffff` | `#ffffff` | `#ffffff` | `#f7f8fb` | `#fdfbf7` | `#f7f9fc` |
| `bg_elevated` | `#edf1f7` | `#edf1f7` | `#f0f2f8` | `#eaedf3` | `#efe9dc` | `#eaeef5` |
| `border_default` | `#d2dae6` | `#cfd7e3` | `#d5dae6` | `#ccd0da` | `#d8cfbe` | `#cbd4e1` |
| `text_primary` | `#111827` | `#0f172a` | `#111827` | `#2c2f45` | `#272119` | `#2e3440` |
| `text_secondary` | `#475569` | `#3b4758` | `#4b5563` | `#4c4f69` | `#574c3f` | `#434c5e` |
| `text_muted` | `#526074` | `#526074` | `#586172` | `#555870` | `#635747` | `#525d70` |
| `accent_primary` | `#036094` | `#3730a3` | `#6d28d9` | `#1347b5` | `#8f4107` | `#284b75` |
| `accent_secondary` | `#6d28d9` | `#0d6861` | `#5b21b6` | `#6120c4` | `#0d665f` | `#214f6b` |
| `status_safe` | `#046c4e` | `#046c4e` | `#046c4e` | `#1c5c13` | `#116931` | `#24581e` |
| `status_warn` | `#92400e` | `#92400e` | `#92400e` | `#7c4004` | `#8f4107` | `#784105` |
| `status_danger` | `#b91c1c` | `#b91c1c` | `#b91c1c` | `#a00b2c` | `#a81818` | `#941e2a` |
| `series_1` | `#0284c7` | `#3730a3` | `#6d28d9` | `#1e66f5` | `#b45309` | `#5e81ac` |
| `series_2` | `#7c3aed` | `#0d6861` | `#a21caf` | `#8839ef` | `#7e22ce` | `#8f5e88` |
| `series_3` | `#059669` | `#046c4e` | `#046c4e` | `#2f7d20` | `#15803d` | `#4f7a43` |
| `series_4` | `#0891b2` | `#035388` | `#0369a1` | `#037ea8` | `#0f766e` | `#3b8796` |
| `series_5` | `#db2777` | `#be185d` | `#be185d` | `#b83295` | `#be185d` | `#6b5b95` |
| `series_6` | `#ea580c` | `#c2410c` | `#c2410c` | `#c84b00` | `#c2410c` | `#ba6347` |
| `series_7` | `#dc2626` | `#b91c1c` | `#b91c1c` | `#d20f39` | `#b91c1c` | `#bf4b56` |
| `series_8` | `#a16207` | `#a16207` | `#a16207` | `#9e6006` | `#a16207` | `#b87c1c` |

#### 2.2.3 `idle-resource` 10-Theme Hex Drift Resolution Table

Programmatically diffed directly against `000-ecosystem-inventory.json`. All 10 overlapping IDs adopt the WCAG AA/AAA-hardened `idle-market`/`idle-sync` hexes (WCAG ratios computed on each theme's `bg_surface`):

| Theme ID | Resolved Slot Diffs (`idle-resource` → Canonical) | Key WCAG Improvement (`text_muted` & `accent_primary` on `bg_surface`) |
| :--- | :--- | :--- |
| `idle-midnight` | `text_muted`: `#6e7f98→#8899b0`; `accent_primary`: **`#38bdf8→#2dd4bf`**; `accent_secondary`: `#a78bfa→#38bdf8`; `series_1`: `#38bdf8→#2dd4bf`; `series_2`: `#a78bfa→#38bdf8` | `text_muted` `4.28→6.01` (**FAIL→AA**); `accent` `8.15→9.38` (users wanting sky blue select `cyan-pulse` swatch). |
| `oled-stealth` | `text_muted`: `#6b7688→#8592a6` | `text_muted` `4.26→6.21` (**FAIL→AA**); `accent` stays `10.51`. |
| `tokyo-night` | `bg_elevated`: `#2f354d→#2a2f45`; `text_muted`: `#6c769b→#9ba6c9`; `accent_primary`: `#7aa2f7→#8cb4ff`; `accent_secondary`: `#bb9af7→#c7aaff`; `status_safe`: `#9ece6a→#a6d872`; `status_warn`: `#e0af68→#ebbd75`; `status_danger`: `#f7768e→#ff99ab`; `series_1`: `#7aa2f7→#8cb4ff`; `series_2`: `#bb9af7→#c7aaff`; `series_3`: `#9ece6a→#a6d872` | `text_muted` `3.26→6.03` (**FAIL→AA**); `accent` `5.78→7.00` (**AA→AAA**). |
| `catppuccin-mocha` | `bg_elevated`: `#313244→#2d2e42`; `text_muted`: `#7f849c→#9da3bc`; `accent_primary`: `#89b4fa→#98bfff`; `accent_secondary`: `#cba6f7→#d2b0ff`; `status_danger`: `#f38ba8→#fa9bb5`; `series_1`: `#89b4fa→#98bfff`; `series_2`: `#cba6f7→#d2b0ff`; `series_7`: `#f38ba8→#fa9bb5` | `text_muted` `4.00→5.91` (**FAIL→AA**); `accent` `7.02→7.91`. |
| `nord-frost` | `bg_elevated`: `#3b4252→#343b4a`; `text_muted`: `#96a2b8→#aebace`; `accent_primary`: `#88c0d0→#96d0e2`; `accent_secondary`: `#81a1c1→#abc9ea`; `status_safe`: `#a3be8c→#b4d49b`; `status_warn`: `#ebcb8b→#f2d596`; `status_danger`: `#bf616a→#ffa8b0`; `series_1`: `#88c0d0→#96d0e2`; `series_3`: `#a3be8c→#b4d49b` | `text_muted` `4.85→6.37`; `accent` `6.24→7.39` (**AA→AAA**). |
| `amber-terminal` | `text_muted`: `#8f7c5c→#a69370`; `status_danger`: `#ef4444→#ff7875` | `text_muted` `4.46→6.02` (**FAIL→AA**); `accent` stays `9.81`. |
| `idle-daylight` | `text_muted`: `#64748b→#526074`; `accent_primary`: `#0284c7→#036094`; `accent_secondary`: `#7c3aed→#6d28d9`; `status_safe`: `#059669→#046c4e`; `status_warn`: `#d97706→#92400e`; `status_danger`: `#dc2626→#b91c1c`; `series_8`: `#ca8a04→#a16207` | `text_muted` `4.76→6.39`; `accent` `4.10→6.76` (**FAIL→AA**). |
| `catppuccin-latte` | `bg_elevated`: `#e6e9ef→#eaedf3`; `text_muted`: `#6c6f85→#555870`; `accent_primary`: `#1e66f5→#1347b5`; `accent_secondary`: `#8839ef→#6120c4`; `status_safe`: `#40a02b→#1c5c13`; `status_warn`: `#df8e1d→#7c4004`; `status_danger`: `#d20f39→#a00b2c`; `series_3`: `#40a02b→#2f7d20`; `series_4`: `#04a5e5→#037ea8`; `series_5`: `#ea76cb→#b83295`; `series_6`: `#fe640b→#c84b00`; `series_8`: `#df8e1d→#9e6006` | `text_muted` `4.65→6.56`; `accent` `4.63→7.62` (**AA→AAA**). |
| `warm-paper` | `text_muted`: `#7a6e5d→#635747`; `accent_primary`: `#b45309→#8f4107`; `accent_secondary`: `#0f766e→#0d665f`; `status_safe`: `#15803d→#116931`; `status_warn`: `#b45309→#8f4107`; `status_danger`: `#b91c1c→#a81818` | `text_muted` `4.82→6.81`; `accent` `4.86→6.94`. |
| `nord-snow` | `bg_elevated`: `#e5e9f0→#eaeef5`; `text_muted`: `#5e6a80→#525d70`; `accent_primary`: `#5e81ac→#284b75`; `accent_secondary`: `#4c7b99→#214f6b`; `status_safe`: `#4f7a43→#24581e`; `status_warn`: `#b87c1c→#784105`; `status_danger`: `#bf4b56→#941e2a` | `text_muted` `5.17→6.30`; `accent` `3.82→8.46` (**FAIL→AAA**). |

#### 2.2.4 Evaluation & Disposition of `idle-sim-craft`'s 2 Unique Themes (`dark`, `light`)

| Slot | `idle-sim-craft` `dark` | `idle-midnight` (Canonical) | Delta / Audit Finding | `idle-sim-craft` `light` | `idle-daylight` (Canonical) | Delta / Audit Finding |
| :--- | :---: | :---: | :--- | :---: | :---: | :--- |
| `bg_canvas` | `#0b0e14` | `#0d1117` | ΔRGB ≤ 3 (near-identical) | `#f4f6fa` | `#f4f6fa` | **Exact match** |
| `bg_surface` | `#131822` | `#141a24` | ΔRGB ≤ 2 (near-identical) | `#ffffff` | `#ffffff` | **Exact match** |
| `bg_elevated` | `#1b2230` | `#1c2433` | ΔRGB ≤ 3 (near-identical) | `#f8fafc` | `#edf1f7` | Slightly brighter tint |
| `border_default` | `#242d3f` | `#2a3447` | Subtle darker border | `#cbd5e1` | `#d2dae6` | Near-identical slate |
| `text_primary` | `#f1f5f9` | `#e6edf7` | Slightly cooler white | `#0f172a` | `#111827` | Near-identical slate |
| `text_secondary` | `#94a3b8` | `#9fb0c7` | `6.93:1` on surface | `#475569` | `#475569` | **Exact match** |
| `text_muted` | `#64748b` | `#8899b0` | **FAIL AA**: `4.06:1` canvas, **`3.74:1` surface**, **`3.35:1` elevated** | `#64748b` | `#526074` | `4.40:1` canvas (**FAIL AA**), `4.76:1` surface |
| `accent_primary` | `#38bdf8` | `#2dd4bf` | Same as swatch `cyan-pulse` (`8.15:1` on `idle-midnight`) | `#0284c7` | `#036094` | **FAIL AA**: `4.10:1` surface, `3.91:1` elevated |
| `accent_secondary` | `#6366f1` | `#38bdf8` | Indigo vs Sky | `#4f46e5` | `#6d28d9` | Indigo vs Violet |
| `status_safe` | `#10b981` | `#34d399` | Darker emerald | `#059669` | `#046c4e` | **FAIL AA**: `3.77:1` surface |
| `status_warn` / `cliff` | `#f97316` | `#fbbf24` | Orange vs Amber (`--status-cliff` remains orange in `idle-sim-craft`'s allowlisted `domain_nikke.css`) | `#c2410c` | `#92400e` | `5.18:1` surface |
| `status_danger` | `#ef4444` | `#f87171` | Standard red | `#dc2626` | `#b91c1c` | `4.83:1` surface |

- **Locked Canonical Preset Count (`16`):** The built-in catalog is locked at **16 canonical WCAG-verified themes** (10 Dark, 6 Light). Legacy IDs map deterministically via `"dark" -> "idle-midnight"` and `"light" -> "idle-daylight"`. `idle-sim-craft`'s `light` is practically identical to pre-hardened `idle-daylight`, and `dark` shares near-identical canvas/surface/elevated luminance with `idle-midnight` while failing WCAG AA on `text_muted` (`3.74:1`).
- **`idle-sim-craft` Initial Swatch Default (`cyan-pulse`):** `idle-sim-craft` sets `cyan-pulse` (`#38bdf8` Dark / `#035388` Light) as its initial `accent_swatch_id` default in `AppThemeDefaults`, preserving its sky-blue identity while achieving full WCAG AA/AAA compliance on both polarities.

---

### 2.3 Canonical 11 Polarity-Aware Accent Swatches & Legacy `idle-resource` Mapping

Every swatch below was verified programmatically to pass **WCAG AAA (`>= 7.0:1`)** against both `idle-midnight` (`#141a24`) and `idle-daylight` (`#ffffff`) and with auto-selected ink (`#120d24` dark ink / `#ffffff` light ink):

| # | Canonical Swatch ID | Display Name | Dark Hex (on `#141a24`) | Dark Auto-Ink (CR) | Light Hex (on `#ffffff`) | Light Auto-Ink (CR) | Origin |
| :-: | :--- | :--- | :---: | :---: | :---: | :---: | :--- |
| 1 | `electric-teal` | `Electric Teal` | `#2dd4bf` (`9.38`) | `#120d24` (`10.17`) | `#0d5650` (`8.52`) | `#ffffff` (`8.52`) | Shared (`market`, `sync`) |
| 2 | `obsidian-emerald` | `Emerald` | `#34d399` (`9.08`) | `#120d24` (`9.85`) | `#045d43` (`7.92`) | `#ffffff` (`7.92`) | Shared (`market`, `sync`) |
| 3 | `sapphire-ice` | `Sapphire` | `#6cb4ff` (`7.99`) | `#120d24` (`8.67`) | `#1e40af` (`8.72`) | `#ffffff` (`8.72`) | Shared (`market`, `sync`) |
| 4 | `soft-lavender` | `Soft Lavender` | `#c4b5fd` (`9.46`) | `#120d24` (`10.26`) | `#5b21b6` (`8.98`) | `#ffffff` (`8.98`) | Shared (`market`, `sync`) |
| 5 | `aurora-rose` | `Aurora Rose` | `#f98ca5` (`7.75`) | `#120d24` (`8.41`) | `#9f1239` (`8.02`) | `#ffffff` (`8.02`) | Shared (`market`, `sync`) |
| 6 | `amber-gold` | `Amber Gold` | `#fbbf24` (`10.46`) | `#120d24` (`11.35`) | `#78430b` (`8.06`) | `#ffffff` (`8.06`) | Shared (`market`, `sync`) |
| 7 | `cyan-pulse` | `Cyan Pulse` | `#38bdf8` (`8.15`) | `#120d24` (`8.84`) | `#035388` (`8.09`) | `#ffffff` (`8.09`) | Shared (`market`, `sync`) |
| 8 | `coral-flame` | `Coral Flame` | `#fb923c` (`7.71`) | `#120d24` (`8.37`) | `#92300f` (`7.92`) | `#ffffff` (`7.92`) | Shared (`market`, `sync`) |
| 9 | `orchid-violet` | `Orchid` | `#e879f9` (`7.09`) | `#120d24` (`7.70`) | `#86198f` (`8.24`) | `#ffffff` (`8.24`) | Shared (`market`, `sync`) |
| 10 | **`mint-frost`** | `Mint Frost` | `#5eead4` (`11.80`) | `#120d24` (`12.80`) | `#0d5550` (`8.63`) | `#ffffff` (`8.63`) | **Retained from `idle-market`** |
| 11 | **`lime-spark`** | `Lime Spark` | `#a3e635` (`11.58`) | `#120d24` (`12.56`) | `#365314` (`8.73`) | `#ffffff` (`8.73`) | **Retained from `idle-sync`** (`peers.json`/`groups.json` safety) |

#### Legacy `idle-resource` `QUICK_ACCENT_PRESETS` (8 Non-Polarity-Aware Swatches) Mapping

| `idle-resource` Swatch ID | Legacy Single Hex | Canonical Swatch Mapping | Note |
| :--- | :---: | :--- | :--- |
| `electric-sky` | `#38bdf8` | `cyan-pulse` | Exact Dark hex match (`#38bdf8`), adds AA/AAA Light `#035388`. |
| `emerald` | `#10b981` | `obsidian-emerald` | Upgraded to WCAG AAA pair (`#34d399` / `#045d43`). |
| `violet` | `#8b5cf6` | `soft-lavender` | Upgraded to WCAG AAA pair (`#c4b5fd` / `#5b21b6`). |
| `amber-gold` | `#f59e0b` | `amber-gold` | Same ID; upgraded to `#fbbf24` / `#78430b`. |
| `rose` | `#f43f5e` | `aurora-rose` | Upgraded to `#f98ca5` / `#9f1239`. |
| `cyan` | `#06b6d4` | `electric-teal` | Upgraded to `#2dd4bf` / `#0d5650`. |
| `tangerine` | `#f97316` | `coral-flame` | Upgraded to `#fb923c` / `#92300f`. |
| `cobalt` | `#3b82f6` | `sapphire-ice` | Upgraded to `#6cb4ff` / `#1e40af`. |

*(Custom hex overrides in `VibeTweaks.accent_override: Option<HexColor>` remain supported for arbitrary user colors, with live WCAG AA/AAA warnings in the Settings panel.)*

---

### 2.4 Typography Scale (COEP-Safe Local / System Stacks)

Zero external Google Fonts or CDN imports (100% compatible with `idle-sim-craft`'s `COEP: require-corp`).

```css
--it-font-sans: "Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI", system-ui, -apple-system, BlinkMacSystemFont, "Roboto", sans-serif;
--it-font-mono: "Cascadia Mono", "JetBrains Mono", "Fira Code", "Consolas", ui-monospace, monospace;
```

| Token | Value (`rem` at `100%` = `16px` root) | Line Height | Default Weight | Typical Usage |
| :--- | :---: | :---: | :---: | :--- |
| `--it-text-xs` | `0.72rem` (`~11.5px`) | `1.35` (`--it-leading-tight`) | `500` | Badges, micro captions, table headers, timestamps. |
| `--it-text-sm` | `0.8125rem` (`13px`) | `1.40` | `400` / `500` | Secondary labels, compact controls, dense tables, tooltips. |
| `--it-text-base` | `0.875rem` (`14px`) | `1.50` (`--it-leading-normal`) | `400` | Default body text, buttons, inputs, list rows. |
| `--it-text-md` | `0.95rem` (`~15.2px`) | `1.45` | `600` | Card titles, dialog subtitles, drawer headers. |
| `--it-text-lg` | `1.125rem` (`18px`) | `1.30` | `600` | Section headers, KPI readouts (`h2`). |
| `--it-text-xl` | `1.35rem` (`~21.6px`) | `1.25` | `700` | Page headings (`h1`), primary hero KPI values. |
| `--it-text-2xl` | `1.65rem` (`~26.4px`) | `1.20` | `700` | Hero summary totals, splash headings. |

- **Font Weight Tokens:** `--it-weight-regular: 400`, `--it-weight-medium: 500`, `--it-weight-semibold: 600`, `--it-weight-bold: 700`.
- **Root Font Scaling:** `VibeTweaks.ui_font_scale_pct` scales `:root { font-size: N%; }` in `85%..=135%` (default `100%`, `5%` stepper or `1%` slider).
- **Tabular Numerals Utility:** `.it-num` applies `font-variant-numeric: tabular-nums; font-feature-settings: "tnum" 1;` — mandatory on all prices, PnL, CPU/RAM/GPU metrics, timers, RTT/drift telemetry, and simulation damage readouts.

### 2.5 Spacing Grid, Border Radii, Shadows, Motion & Z-Index Tiers

#### 4px / 8px Material-Aligned Spacing Scale

| Token | Value | Notes |
| :--- | :---: | :--- |
| `--it-space-0` | `0px` | Reset / flush edges. |
| `--it-space-1` | `4px` | Icon-to-badge tight gap, micro padding. |
| `--it-space-2` | `8px` | Icon-to-label gap, button group gap, tight vertical rhythm. |
| `--it-space-3` | `12px` | Compact card padding, form row gap, toolbar horizontal pad. |
| `--it-space-4` | `16px` | Default section/card gap, standard horizontal pad. |
| `--it-space-5` | `20px` | Modal padding, comfortable card padding alt. |
| `--it-space-6` | `24px` | Major section break, dialog outer separation. |
| `--it-space-8` | `32px` | Page empty-state vertical pad, spacious layout breaks. |

#### Border Radii & Corner Presets *(fixes `idle-market` `:root` vs `modern` drift!)*

| Token | `Sharp` | **`Modern` (Default = `:root`)** | `Soft` | Usage |
| :--- | :---: | :---: | :---: | :--- |
| `--it-radius-xs` | `2px` | **`4px`** | `6px` | Checkboxes, gear pips, tiny tags. |
| `--it-radius-sm` | `4px` | **`6px`** | `10px` | Buttons, inputs, selects, tooltips. |
| `--it-radius-md` | `6px` | **`10px`** | `14px` | Inner tiles, popovers, inline banners. |
| `--it-radius-lg` | `8px` | **`14px`** | `20px` | Cards, modals, studio preview frames. |
| `--it-radius-pill` | `999px` | **`999px`** | `999px` | Pills, badges, toggle switches, segmented tracks. |

#### Elevation / Shadow Tiers *(fixes `idle-resource` undefined `--shadow-md`!)*

| Token | `Liquid` / `Subtle` | `Crisp` (`0px` blur) | Usage |
| :--- | :--- | :--- | :--- |
| `--it-shadow-none` | `none` | `none` | Flat recessed elements, inline rows. |
| `--it-shadow-card` | `inset 0 1px 0 var(--it-glass-rim-highlight), inset 0 0 0 1px color-mix(in oklch, var(--it-text-primary) 7%, transparent), 0 10px 28px -10px color-mix(in oklch, var(--it-bg-canvas) 50%, transparent)` | `none` | Plane 1 cards. |
| `--it-shadow-popover` | `inset 0 1px 0 var(--it-glass-rim-highlight), 0 14px 36px -8px color-mix(in oklch, var(--it-bg-canvas) 72%, transparent)` | `0 8px 24px -4px color-mix(in oklch, var(--it-bg-canvas) 65%, transparent)` | Dropdowns, popovers, tooltips (replaces `--shadow-md`). |
| `--it-shadow-modal` | `0 20px 56px -12px color-mix(in oklch, var(--it-bg-canvas) 82%, transparent)` | `0 18px 48px -8px color-mix(in oklch, var(--it-bg-canvas) 76%, transparent)` | Modals, slide-over overlay drawers. |

#### Motion Tokens & `prefers-reduced-motion`

| Token | Default | `prefers-reduced-motion: reduce` | Usage |
| :--- | :---: | :---: | :--- |
| `--it-ease-fast` | `120ms cubic-bezier(0.2, 0.8, 0.2, 1)` | `0ms` | Hover fills, focus rings, icon state flips. |
| `--it-ease-med` | `180ms cubic-bezier(0.2, 0.8, 0.2, 1)` | `0ms` | Tab highlights, switches, accordions, popovers. |
| `--it-ease-swap` | `220ms cubic-bezier(0.22, 1, 0.36, 1)` | `0ms` | View transitions, drawer slides, modal enter. |

#### Z-Index Layers *(replaces raw `2, 4, 25, 40, 55, 60, 65, 100, 120, 200` scattered across apps)*

| Token | Value | Layer |
| :--- | :---: | :--- |
| `--it-z-base` | `0` | Normal flow content & Plane 0/1 cards. |
| `--it-z-raised` | `4` | Dragged queue/overview card (`z=4`), sticky table headers. |
| `--it-z-sidebar` | `15` | Collapsible navigation rail / sidebar. |
| `--it-z-topbar` | `20` | Sticky / frosted top bar. |
| `--it-z-banner` | `25` | Sticky contextual / return banners. |
| `--it-z-drawer` | `55` | Overlay slide-over drawers. |
| `--it-z-modal` | `80` | Modal backdrop & card. |
| `--it-z-popover` | `120` | Dropdowns, `InfoTip` / `GlossaryTerm` tooltips, emergency/overflow popovers. |
| `--it-z-toast` | `160` | In-window transient toast notices. |
| `--it-z-shutdown` | `200` | Full-window critical shutdown / blocking overlay. |

---

## 3. Density & Spatial Layout Guidelines (`Comfortable` vs `Compact`)

### 3.1 Concrete Numeric Specification Table

Every interactive control inside the same row aligns to the **exact same height token** (`--it-control-h` == `--it-btn-h` == `--it-input-h`), eliminating Phase 0's `idle-resource` `32px` search vs `30px` button mismatch and `idle-sync`'s 9 competing button heights (`18..36px`).

| Metric / CSS Variable | `Comfortable` (Default) | `Compact` (`data-it-density="compact"`) | Notes |
| :--- | :---: | :---: | :--- |
| **Button Default Height** (`--it-control-h`) | **`34px`** (`max(34px, 2.125rem)`) | **`28px`** (`max(28px, 1.75rem)`) | Unifies `market`/`resource` `30px`, `sync` `28px`, `sim-craft` `36px`. |
| **Button Default Padding** (`--it-btn-pad`) | `0 14px` | `0 10px` | Vertical centering via `inline-flex; align-items: center`. |
| **Button Small Height** (`--it-control-h-sm`) | **`28px`** (`max(28px, 1.75rem)`) | **`24px`** (`max(24px, 1.5rem)`) | For inline row actions, card header tools, pill actions. |
| **Button Small Padding** (`--it-btn-pad-sm`) | `0 10px` | `0 8px` | Fixes `idle-market` `.btn-xs` > `.btn-sm` bug. |
| **Icon Button Square (Default)** (`--it-icon-btn-size`) | **`34px × 34px`** | **`28px × 28px`** | Strict `1:1` aspect ratio (`flex: none`), fixes `idle-sync` `28×24px`. |
| **Icon Button Square (Small)** (`--it-icon-btn-size-sm`) | **`28px × 28px`** | **`24px × 24px`** | Strict `1:1` hit target minimum (`24px` floor). |
| **Text / Search / Number Input & Select Height** | **`34px`** (`pad: 0 12px`) | **`28px`** (`pad: 0 10px`) | 100% height parity with default buttons (`select` reserves `28px` right pad for chevron). |
| **Top Bar Height** (`--it-topbar-h`) | **`52px`** (`pad: 0 16px`) | **`44px`** (`pad: 0 12px`) | `idle-sync` media bar uses `44px` (`Compact` zone); dashboard apps use `52px`. |
| **Sidebar Expanded Width** (`--it-sidebar-w`) | **`216px`** | **`188px`** | Matches `market`/`sim-craft` `216–220px`; tighter when Compact. |
| **Sidebar Collapsed Width** (`--it-sidebar-w-collapsed`) | **`60px`** | **`52px`** | Centered square icon hits (`34px` / `28px`). |
| **Sidebar Nav Item Height** (`--it-nav-item-h`) | **`36px`** (`pad: 0 10px`) | **`30px`** (`pad: 0 8px`) | `gap: 10px` (Comf.) / `8px` (Comp.) between icon and label. |
| **Status Footer Height** (`--it-footer-h`) | **`28px`** (`pad: 0 12px`) | **`24px`** (`pad: 0 10px`) | Optional shell slot (`market`/`resource`). |
| **Card Padding** (`--it-card-pad`) | **`16px`** | **`12px`** | Applied uniformly on `.it-card`. |
| **Card Internal Gap** (`--it-card-gap`) | **`12px`** | **`8px`** | Flex/Grid column gap inside `.it-card` (NO extra `margin-bottom` on `.it-card-head`!). |
| **KPI Tile Padding** (`--it-kpi-pad`) | **`12px 14px`** | **`8px 10px`** | Compact telemetry/stat blocks. |
| **Page / Section Grid Gap** (`--it-page-gap`) | **`16px`** | **`12px`** | Gap between cards and major grid panes (fixes `idle-sync` unused `--page-gap`). |
| **Table Row Height** (`--it-table-row-h`) | **`38px`** (`pad: 8px 12px`) | **`30px`** (`pad: 5px 10px`) | Header row `34px` (Comf.) / `28px` (Comp.); numeric columns right-aligned `.it-num`. |
| **Modal Padding** (`--it-modal-pad`) | **`20px 24px`** | **`16px 20px`** | Standardized max-widths: `sm 480px`, `md 640px`, `lg 840px`, `xl 1040px`. |
| **Drawer Width** (`--it-drawer-w`) | **`340px`** (push) / **`420px`** (overlay) | **`320px`** (push) / **`380px`** (overlay) | `idle-sync` pins `340px` via `--is-slideover-width` to match `webview_bounds.rs`. |

### 3.2 Per-Zone Density Override (`data-it-density="compact"`)

CSS modifier rules match `[data-it-density="compact"]` on **any subtree element**, not only `:root`. This lets a `Comfortable` application host a `Compact` zone seamlessly:

- **`idle-sync`:** Global Settings/Home shell stays `Comfortable` (`data-it-density="comfortable"` on root), while the 44px media topbar, 40px contextual strips, and 340px Queue/Friends/Inbox push-drawer explicitly declare `data-it-density="compact"` so media playback gets maximum screen area.
- **`idle-resource`:** Standard/Pro dashboard views default to `Comfortable`; Mini HUD (`400×620`) switches its root container to `data-it-density="compact"` (`8px` viewport pad).
- **`idle-market` / `idle-sim-craft`:** Users toggle global `Comfortable` / `Compact` in Settings; high-density tables or toolbars (e.g., Arena Optimizer filters, Order Blotter) may opt into a `Compact` zone locally.

### 3.3 Material/Google-Aligned Spatial & Glass Layout Rules

1. **Button Group Spacing:** Adjacent buttons inside a toolbar or dialog footer use `gap: var(--it-space-2)` (`8px` default; `4px` only inside tight segmented tracks or inline table row micro-actions). Primary action sits **rightmost** in modal footers (`Cancel` left, `Confirm/Save` right).
2. **Icon-to-Label Gap:** Leading/trailing icons inside buttons, nav items, tabs, and pills use `gap: var(--it-space-2)` (`8px`) in `Comfortable` or `gap: var(--it-space-1)` (`4px`–`6px`) in `Compact`. Optical icon sizes match button height: `16px` (`Sm`) in `34px`/`28px` buttons, `14px` (`Xs`) in `24px` buttons.
3. **Zero Double-Stacked Header Margins:** `.it-card` sets `display: flex; flex-direction: column; gap: var(--it-card-gap);`. Child `.it-card-head` MUST have `margin: 0` (fixes `idle-market`'s `14px + 12px = 26px` double gap).
4. **Minimum Hit Targets:** No clickable button, icon button, close `×`, or disclosure trigger may be smaller than **`24px × 24px`** (in `Compact`) or **`28px × 28px`** (in `Comfortable`). Inline `InfoTip` circles use a `24×24px` hit box around the `16px` visible glyph.
5. **3-Plane `GlassIntensity` Blur Budget (No-Nested-Blur Leaf Rule):**
   - **Plane 0 (Canvas):** Solid `--it-bg-canvas` + optional radial ambient glows gated by `--it-ambient-glow-opacity`. **Zero blur.**
   - **Plane 1 (Data Cards / Tables / Modals):** Translucent tinted fill (`--it-glass-surface`) + top specular rim + subtle shadow. **Zero `backdrop-filter`** — cards NEVER blur content behind them, keeping text contrast sharp and GPU load low.
   - **Plane 2 (Floating Leaf Chrome — Topbar, Sidebar, Popovers, Tooltips):** `backdrop-filter: blur(var(--it-glass-blur)) saturate(var(--it-glass-saturate))` is applied **strictly on a leaf `::before` pseudo-element** (or non-nesting popover container) with `pointer-events: none; z-index: -1;`. No blurred element may ever contain another blurred descendant!
   - **`Liquid` Default (`idle-market`):** `--it-glass-blur: 20px; --it-glass-saturate: 180%` on Plane 2 leaf chrome only.
   - **`Subtle`:** `--it-glass-blur: 12px; --it-glass-saturate: 145%`.
   - **`Crisp` Default (`idle-sync`, `idle-resource`, `idle-sim-craft`):** `--it-glass-blur: 0px; --it-glass-saturate: 100%; backdrop-filter: none;` — gaming-safe and zero compositor overdraw.
   - **`@media (prefers-reduced-transparency: reduce)`:** Automatically collapses all three tiers to `Crisp` (`100%` opaque, `0px` blur).

---

## 4. 100% Mechanical AI Guardrails (`idle-theme-check` + AI Contract)

### 4.1 Deterministic Static Lint Rules (`IT001`–`IT012`)

`idle-theme-check` scans `.css`, `.rs`, `.ts`, `.tsx`, `.js`, and `.html` files deterministically (zero LLM dependency, exit code `1` on any `error`):

| Rule ID | Name | Default Severity | Exact Mechanical Check | Allowlist Escape Hatch (`idle-theme-check.toml`) |
| :--- | :--- | :---: | :--- | :--- |
| **`IT001`** | **No Raw Colors** | `error` | Rejects `#rgb`/`#rrggbb`/`#rrggbbaa`, `rgb(...)`, `rgba(...)`, `hsl(...)`, `hsla(...)`, `oklch(...)` literals outside token definitions (uses `var(--it-*)` or `color-mix(in oklch, var(--it-*))`). | `allow_color_files` (e.g., `palettes_*.rs`, `domain_nikke.css`, `kit_report/html.rs`, `tray/renderer/draw.rs`). |
| **`IT002`** | **No Raw Dimension Literals** | `error` | Rejects raw `px`/`rem` literals on `margin*`, `padding*`, `gap`, `row-gap`, `column-gap`, `border-radius`, `font-size`, and integer `z-index` outside `tokens.css` / `domain_layout.css` (allows `0`, `1px` borders, `999px` pill, `100%`). | `allow_layout_files` (e.g., `idle-sync` `domain_layout.css`, `svg` chart files). |
| **`IT003`** | **No Raw Inline UI `<svg>`** | `error` | Rejects `<svg>` tags in UI source files outside `idle-theme-icons` unless tagged with `data-it-chart="true"` (data-viz charts) or inside an allowlisted brand-logo file. | `allow_svg_files` (e.g., `chart_svg.rs`, `equity_chart/`, `nikke.svg`, `assets/icons/**`). |
| **`IT004`** | **No Banned Emoji / Unicode UI Icons** | `error` | Rejects UI emojis & icon symbols inside buttons, labels, nav items, and RSX/TS strings (`⚙`, `☀`, `🌙`, `☾`, `🔍`, `🏠`, `👥`, `⚔`, `🎯`, `🧪`, `🧠`, `🛡`, `🔐`, `📌`, `📜`, `💾`, `📁`, `📋`, `🗑`, `🎲`, `🏆`, `📊`, `📈`, `⚡`, `🌡`, `✉`, `▶`, `⏸`, `■`, `↻`, `✓`, `✕`, `⚠`, `★`, `☆`, `▾`, `▴`, `▸`, `▲`, `▼`, `⋯`, `⋮⋮`, `•••`, `⇄`, `↔`, `‹`, `›`, `−`). Flags ASCII `i`/`?` inside info-tip circles. | `allow_unicode_patterns` (e.g., printable prose, test assertions, currency symbols, real data labels). |
| **`IT005`** | **Single-Tooltip Rule** | `error` | Rejects native HTML `title:` (RSX) / `title=` (HTML) / `.title =` (TS) attributes where `ItInfoTip` or `aria-label` is required. | `allow_native_title_files` (initially empty once migrated). |
| **`IT006`** | **Button Parity Rule** | `error` | Every RSX `button {` (or TS `createElement("button")`) MUST declare a canonical `.it-btn` / `.it-icon-btn` / `.it-tab` / `.it-segmented-btn` class (within 8 lines in RSX) and standalone icon buttons MUST include `aria-label`. | None (use `ItButton` / `ItIconButton` primitives). |
| **`IT007`** | **Approved Classes & Defined Vars** | `error` | Rejects referencing any `var(--it-*)` not defined in `ai/manifest.json` (catches `idle-sim-craft`'s `--accent-soft` and `idle-resource`'s `--shadow-md` typos!), and warns on undeclared custom `.it-*` classes not in `manifest.json`. | `allow_var_prefixes` (e.g., `["--series-", "--burst-", "--elem-", "--ol-", "--is-"]`). |
| **`IT008`** | **No Nested `backdrop-filter`** | `error` | Statically enforces the 3-plane blur budget: `backdrop-filter` / `-webkit-backdrop-filter` allowed only on selectors registered as Plane 2 leaf chrome (`::before` or popover root) in `manifest.json`; forbids declaring it on Plane 1 cards or nested descendants. | None. |
| **`IT009`** | **No Legacy Unprefixed Vars** | `warn` (Stage A) → `error` (Stage B) | Flags usage of unprefixed legacy `:root` variables (`--bg-*`, `--text-*`, `--accent-*`, `--status-*`, `--space-*`, `--radius-*`) so migration completion is mechanically verifiable. | Disabled only while `legacy_stage = "a"`. |
| **`IT010`** | **No External CDN Assets (`COEP`)** | `error` | Rejects `http://`/`https://` URLs inside CSS `@import`/`url(...)` and HTML `<link rel="stylesheet">`/`<script src=...>`. | `allow_external_url_files` (e.g., `idle-sim-craft` `server.rs` OAuth popup). |
| **`IT011`** | **Safety & Hygiene** | `error` | Rejects `unsafe`, production `.unwrap()`/`.expect()`/`panic!()` outside `#[cfg(test)]`, non-UTF-8 or CRLF line endings, and local `[patch."https://github.com/IdleThought/idle-theme.git"]` committed in `.cargo/config.toml`. | `allow_unsafe_files` (quarantined platform FFI in consumers). |
| **`IT012`** | **File-Size & Modularity Caps** | `warn` / `error` | Enforces `.css <= 350`, `main.rs <= 150`, `lib.rs`/`mod.rs <= 120`, other `.rs <= 400`, `*_tests.rs <= 600` (configurable per consumer so `idle-market`'s `<= 900` cap works seamlessly). | Configurable `max_lines` overrides in `idle-theme-check.toml`. |

### 4.2 Consumer Configuration File (`.idle-theme-check.toml`, `idle-theme-check.toml` fallback)

```toml
schema_version = 1
app_id = "idle-sim-craft"
legacy_stage = "strict" # "compat" (alias "a") = warn IT009, "strict" (alias "b") = error IT009
scan_paths = ["crates/idle-sim-craft-app/src", "assets/styles"]
allow_var_prefixes = ["--burst-", "--elem-", "--ol-"]
allow_vars = ["--status-cliff"]
allow_color_files = ["assets/styles/domain_nikke.css"]
allow_svg_files = ["assets/icons/games/nikke.svg", "crates/idle-sim-craft-app/src/screens/activity.rs"]
allow_external_url_files = ["crates/idle-sim-craft-app/src/server.rs"]
allow_unsafe_files = ["crates/idle-sim-craft-app/src/platform/**"]

[max_lines]
css = 350
rs = 400
rs_test = 600
```

### 4.3 Auto-Generated `ai/manifest.json` Schema

Exported deterministically (sorted keys, LF-only) by `cargo xtask export-contract` into `ai/manifest.json`:

```json
{
  "$schema": "https://idle-theme.local/schema/manifest-v1.json",
  "schema_version": "1.0.0",
  "idle_theme_version": "0.1.0",
  "msrv": "1.95",
  "css_prefix": "--it-",
  "class_prefix": "it-",
  "tokens": {
    "colors": ["--it-bg-canvas", "--it-bg-surface", "..."],
    "typography": ["--it-font-sans", "--it-font-mono", "--it-text-xs", "..."],
    "spacing": ["--it-space-0", "--it-space-1", "--it-space-2", "..."],
    "radii": ["--it-radius-xs", "--it-radius-sm", "--it-radius-md", "--it-radius-lg", "--it-radius-pill"],
    "shadows": ["--it-shadow-none", "--it-shadow-card", "--it-shadow-popover", "--it-shadow-modal"],
    "motion": ["--it-ease-fast", "--it-ease-med", "--it-ease-swap"],
    "z_index": ["--it-z-base", "--it-z-raised", "--it-z-sidebar", "--it-z-topbar", "..."],
    "density_vars": ["--it-control-h", "--it-btn-pad", "--it-topbar-h", "--it-card-pad", "..."],
    "glass_plane2_leaf_selectors": [".it-topbar::before", ".it-sidebar::before", ".it-popover", ".it-infotip-popover"]
  },
  "themes": [
    {
      "id": "idle-midnight",
      "name": "Idle Midnight",
      "kind": "dark",
      "aliases": ["dark"],
      "wcag_text_primary_on_surface": 14.81,
      "wcag_text_muted_on_surface": 6.01,
      "palette": { "bg_canvas": "#0d1117", "...": "..." }
    }
  ],
  "accent_swatches": [
    { "id": "electric-teal", "name": "Electric Teal", "dark_hex": "#2dd4bf", "light_hex": "#0d5650" }
  ],
  "densities": {
    "comfortable": { "control_h_px": 34, "control_h_sm_px": 28, "topbar_h_px": 52, "card_pad_px": 16, "page_gap_px": 16, "table_row_h_px": 38 },
    "compact":     { "control_h_px": 28, "control_h_sm_px": 24, "topbar_h_px": 44, "card_pad_px": 12, "page_gap_px": 12, "table_row_h_px": 30 }
  },
  "glass_modes": ["liquid", "subtle", "crisp"],
  "icons": [
    { "id": "Settings", "slug": "settings", "category": "nav", "default_size_px": 16, "aria_hint": "Settings" }
  ],
  "components": [
    {
      "id": "ItButton",
      "category": "Actions & Controls",
      "css_classes": [".it-btn", ".it-btn-primary", ".it-btn-danger", ".it-btn-warn", ".it-btn-ghost", ".it-btn-sm"],
      "variants": ["default", "primary", "danger", "warn", "ghost"],
      "sizes": ["default", "sm"],
      "states": ["default", "hover", "active", "focus-visible", "disabled", "loading"],
      "aria_requirements": "Visible label required; disabled sets disabled attr + aria-busy when loading."
    }
  ],
  "allowlisted_domain_namespaces": {
    "idle-market":   ["--series-price", "--series-vwap", "--series-bull", "--series-spy", "--series-shadow", "--series-volume", "--series-bear", "--series-signal"],
    "idle-resource": ["--series-cpu", "--series-ram", "--series-gpu", "--series-net-down", "--series-net-up", "--series-disk", "--series-temp", "--series-pinned"],
    "idle-sim-craft":["--status-cliff", "--burst-*", "--elem-*", "--ol-*"],
    "idle-sync":     ["--is-chrome-height", "--is-pairing-banner-height", "--is-waiting-strip-height", "--is-browse-strip-height", "--is-slideover-width", "--is-settings-rail-width"]
  },
  "lint_rules": ["IT001", "IT002", "IT003", "IT004", "IT005", "IT006", "IT007", "IT008", "IT009", "IT010", "IT011", "IT012"]
}
```

> **Note on WCAG Ratios:** All `wcag_*` values shown in the schema example above are illustrative only. In production, `ai/manifest.json` WCAG ratios are computed programmatically from canonical sRGB hex values by `idle-theme-check export-contract` (WCAG 2.1 relative luminance, `0.04045` linearization threshold, rounded to 2 decimals) and verified by automated AA/AAA tests across all 16 built-in themes and 11 polarity-aware accent swatches.

### 4.4 Auto-Generated `ai/AI_UI_CONTRACT.md` Structure & Stop-and-Propose Protocol

`ai/AI_UI_CONTRACT.md` is kept concise (`<= 250` lines) so consuming repos can link or embed it directly inside their `AGENTS.md` / system instructions:

1. **Header & Version Stamp:** Exact `idle-theme` version tag, MSRV, and generation command.
2. **Non-Negotiable UI Rules (Top 10):** Use only `--it-*` tokens, `.it-*` classes, `It*` Dioxus primitives / TS helpers, `IconId` SVGs, Single-Tooltip, Button Parity, No Nested Blur, Tabular Numerals (`.it-num`), COEP-safe local fonts, and `idle-theme-check` pass required.
3. **Quick Lookup Tables:** Density numbers, available `IconId` slugs, available `It*` components + variants, allowlisted domain namespaces for each app.
4. **Mandatory Stop-and-Propose Protocol (Verbatim Contract):**

> Whenever an AI coding agent working inside `idle-market`, `idle-resource`, `idle-sync`, or `idle-sim-craft` needs a UI component, variant, color/spacing/motion token, or icon that does **NOT** already exist in `ai/manifest.json`, the agent MUST **STOP** before inventing local CSS, raw hex values, raw pixel spacings, inline SVGs, or emoji placeholders, and emit the exact structured proposal below to the user:
>
> ```markdown
> [IDLE-THEME PROPOSAL]
> - Consuming App & Screen: <app-id> — <repo-relative file path / route>
> - Gap Type: <Component | Variant | Token | Icon | Domain Namespace Extension>
> - Requested Name: <e.g., IconId::Filter / .it-stepper / --it-z-banner>
> - Closest Existing Primitive: <existing It* / IconId / --it-* token and why it falls short>
> - Scope Assessment: <Reusable across 2+ apps (add to idle-theme) | App-domain only (allowlist in idle-theme-check.toml)>
> - Proposed Spec: <API/props, states, Comfortable vs Compact sizing, ARIA/keyboard, WCAG notes>
> - Workaround Blocked: Confirm whether I should (A) add this to idle-theme & tag a release, (B) allowlist as app-domain in idle-theme-check.toml, or (C) reuse the closest existing primitive.
> ```
>
> The agent waits for explicit user confirmation before writing any new token, component, icon, or allowlist entry.
