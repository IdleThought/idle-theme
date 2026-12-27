# 004 — Post-Migration Cross-Fleet Component & UX Consistency Audit (Phase 5A)

- **Phase:** Phase 5A — Post-Migration Cross-Fleet Component & UX Consistency Audit
- **Baseline:** `idle-theme` `v0.1.4` (`legacy_stage = "strict"` across all 4 consumer apps)
- **Status:** Audit Complete — Peer-Review Backlog Proposed for `v0.2.0`
- **Audit Mode:** Strictly read-only across all 5 repositories (`idle-theme`, `idle-sim-craft`, `idle-resource`, `idle-market`, `idle-sync`); zero runtime, CSS, TOML, `ai/`, `ts/`, or `.run/` files modified
- **Companion Specs:** [001-architecture.md](./001-architecture.md) · [002-tokens-density-guidelines.md](./002-tokens-density-guidelines.md) · [003-component-icon-catalog.md](./003-component-icon-catalog.md)
- **Target Milestone:** `v0.2.0`

> **Evidence & Hygiene Rule:** Every metric, count, and finding below cites exact repo-relative file paths (`<repo>: <path>`). No local filesystem paths, file URIs, usernames outside `IdleThought`, or external CDN URLs appear anywhere in this document.

---

## 1. Executive Summary & Cross-Fleet Metrics Scoreboard

Phase 4 migrations successfully solved token hygiene, color purity, icon SVG unification, and `idle-theme-check` `legacy_stage = "strict"` enforcement across all four consumer repositories. However, **token migration did not yield component adoption**: the four apps share `--it-*` tokens and `ItAppearanceSettingsPanel`, yet still largely ship app-local shells, raw `<button class="it-btn ...">` markup, unstyled `<select>` elements, custom `<table>` trees, duplicate cards/badges, and bespoke overlay wrappers.

Across `idle-theme-dioxus` (`crates/idle-theme-dioxus/src/lib.rs`), there are **56 exported `It*` Dioxus components**: 9 Shell, 5 Containers, 16 Controls, 10 Data/Media, 12 Feedback/Overlays, and 4 Provider/Icon/Settings primitives.

| Metric | `idle-sim-craft` | `idle-resource` | `idle-market` | `idle-sync` (TS/Tauri) | Fleet Total |
| :--- | ---: | ---: | ---: | ---: | ---: |
| **UI Stack** | Dioxus 0.7 Desktop + Axum LiveView | Dioxus 0.7 Desktop + Win32 Tray/Taskbar | Dioxus 0.7 Desktop + Tray | Tauri 2 + Vanilla TS / Vite | 3 Dioxus + 1 TS |
| **Authored CSS Files** | 10 | 18 | 24 | 14 *(+2 generated)* | **66 authored** |
| **Authored CSS LOC** | **2,220** | **3,683** | **5,653** | **3,340** *(excl. 4,410 gen)* | **14,896 LOC** |
| **Est. Deletable / Structural CSS LOC** | ~880 (40%) | ~1,347 (37%) | ~2,158 (38%) | ~1,340 (40%) | **~5,725 LOC (38.4%)** |
| **Est. Genuine Domain CSS LOC** | ~1,340 (60%) | ~2,336 (63%) | ~3,495 (62%) | ~2,000 (60%) | **~9,171 LOC (61.6%)** |
| **`It*` Components Adopted (of 56)** | **10 / 56 (17.9%)** | **5 / 56 (8.9%)** | **9 / 56 (16.1%)** | N/A (`createItIcon`: 61, 16 `.it-*` classes, `0` `createItThemeToggle`) | Low component adoption |
| **Shell Primitives Adopted** (`ItAppShell`/`ItTopBar`/`ItSidebar`/`ItNavItem`/`ItStatusFooter`/`ItSettingsShell`) | **0 / 6** | **0 / 6** | **0 / 6** | **0 / 6** (`.it-topbar`/`.it-sidebar` unused) | **0% fleet adoption** |
| **Raw `button {` / Raw `.it-btn` Markup** | 28 raw `button` (11 raw `.it-btn`; 189 `ItButton` refs) | 130 raw `button` (**149 raw `.it-btn`**, `0` `ItButton`) | 344 raw `button` (**374 stacked `.it-btn btn`**, `0` `ItButton`) | 40 raw buttons via `dom.ts` (106 `.it-btn`, overridden by `.chrome-btn`) | **542 raw buttons / 640 raw `.it-btn`** |
| **Raw `<select>` vs `ItSelect`** | 24 raw / **0 `ItSelect`** | 28 raw (29 `.select-wrap`, 31 `ChevronDown`) / **0 `ItSelect`** | 13 raw (10 `.select-wrap`) / **0 `ItSelect`** | 3 raw `.select-input` | **68 raw / 0 `ItSelect`** |
| **Raw `<table>` vs `ItDataTable`** | 0 | 3 (incl. `ProcessTable`) / **0 `ItDataTable`** | 47 (38 `.table-clean`, 10 `.data-table`) / **0 `ItDataTable`** | 1 `.diag-table` | **51 raw / 0 `ItDataTable`** |
| **App-Local Cards vs `ItCard`** | 150 `.card` + 77 `.card-elevated` / **0 `ItCard`** | 203 `.card` / **0 `ItCard`** | 357 `.card` / **1 `ItCard`** (2 refs) | 20 `sectionCard` + 6 `.info-card` + 1 `.telemetry-card` (7 `.it-card` in Appearance) | **814 local / 1 `ItCard`** |
| **App-Local Badges/Pills vs `ItBadge`** | 569 `.pill` (incl. 51 `.pill-cliff`) / **0 `ItBadge`** | 92 `.badge-*` (incl. `.badge-info`, `.badge-muted`) / **0 `ItBadge`** | 401 `.badge-*` + 152 `.status-pill` / **0 `ItBadge`** | 30 `.status-pill` + 1 `.role-pill` + 2 `.tile-badge` (`1` `.it-badge`) | **1,247 local / 0 Dioxus `ItBadge`** |
| **Local Tooltip / Confirm Wrappers** | `info_tip.rs` (38 LOC, 28 calls) + 51 `.tooltip-wrap-multiline` | `info_tip.rs` (321 LOC, 89 calls) | `glossary_term.rs` (450 LOC, 196 calls) + `slide_to_confirm.rs` (552 LOC, 15 refs) | `tooltip.ts` (129 LOC, `attachItTooltip`) | **1,361 LOC Rust + 129 LOC TS** |

> **Adopted `It*` Inventory per Dioxus App:**
> - `idle-sim-craft` (**10 / 56**): `ItAppearanceSettingsPanel`, `ItBanner`, `ItButton`, `ItIcon`, `ItIconButton`, `ItInfoTip`, `ItStatusDot`, `ItThemeProvider`, `ItThemeToggle`, `ItTooltip`.
> - `idle-resource` (**5 / 56**): `ItAppearanceSettingsPanel`, `ItIcon`, `ItIconButton`, `ItThemeProvider`, `ItThemeToggle`.
> - `idle-market` (**9 / 56**): `ItAppearanceSettingsPanel`, `ItCard`, `ItIcon`, `ItIconButton`, `ItSpinner`, `ItSwitch`, `ItThemeProvider`, `ItThemeToggle`, `ItTooltip`.

---

## 2. Shell, Navigation & Chrome Inconsistencies ("Same-Family Feel")

### 2.1 Theme Quick-Toggle (`ItThemeToggle` / `createItThemeToggle`)

**Ground-Truth Verification:** Earlier ecosystem notes referenced a literal `"Light"`/`"Dark"` text toggle in `idle-resource`. Current source verification shows `idle-resource` **has already retired** that text button in favor of `ItThemeToggle` (`idle-resource: crates/idle-resource-app/src/components/shell/topbar.rs:87-91`), and uses canonical `theme_toggle_icon` / `theme_toggle_label` inside the narrow-viewport overflow menu (`idle-resource: crates/idle-resource-app/src/components/shell/topbar_menus.rs:150-165`). Both `idle-sim-craft` (`crates/idle-sim-craft-app/src/components/topbar.rs:187-190`) and `idle-market` (`crates/idle-market-app/src/components/shell/topbar.rs:534-539`) also render `ItThemeToggle`.

**Remaining Drift Across the 4 Apps:**

| App | File Citation | Control | Size | Placement in TopBar | Tooltip & Context Hygiene |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `idle-sim-craft` | `crates/idle-sim-craft-app/src/components/topbar.rs:187-190` | `ItThemeToggle` | **Default (`34×34px`)** next to `.is-sm` pills | Far right: `[Console] [ThemeToggle] [Settings]` | Reads `ItThemeProvider` context; bottom tooltip |
| `idle-resource` | `crates/idle-resource-app/src/components/shell/topbar.rs:87-91` | `ItThemeToggle` | `ItButtonSize::Sm` (`28×28px`) | Left edge of right cluster: `[ThemeToggle] [Pause] [Tray] [+ Pin] [Snapshot] [⋯]` | Reads context; bottom tooltip |
| `idle-market` | `crates/idle-market-app/src/components/shell/topbar.rs:534-539` | `ItThemeToggle` | `ItButtonSize::Sm` (`28×28px`) | Middle of right cluster: `[Export AI Bundle] [ThemeToggle] [Emergency ▾]` | Passes manual `kind: Some(active_theme_kind)` instead of context |
| `idle-sync` | `apps/idle-sync-desktop/ui/src/views/topbar.ts:183-244` | **MISSING (`0` calls)** | N/A | Absent — 3 clicks into `Settings -> Appearance & Themes -> Appearance Mode` | `createItThemeToggle` already exported in `theme/theme_apply.ts` (`idle-theme: ts/theme_apply.ts`), but **lacks `.it-tooltip`** (sets `aria-label` only) |

Also note `idle-sync` renders `Settings` as a labeled `.topbar-pill-btn` rather than an `ItIconButton` gear icon (`apps/idle-sync-desktop/ui/src/views/topbar.ts:219-223`).

### 2.2 TopBar, Sidebar / NavRail, AppShell & StatusFooter (`0%` Adoption)

All four apps bypass `ItAppShell`, `ItTopBar`, `ItSidebar`, `ItNavItem`, and `ItStatusFooter`:

| Chrome Region | `idle-sim-craft` | `idle-resource` | `idle-market` | `idle-sync` |
| :--- | :--- | :--- | :--- | :--- |
| **Shell Wrapper** | `components/shell.rs` + `assets/styles/app_shell.css` (`.app-shell`, `.workspace-body`) | `components/shell/app_shell.rs` + `assets/styles/base.css` (CSS Grid 3-row `.app-shell` + `data-view-mode`) | `components/shell/mod.rs` + `assets/styles/shell_sidebar.css` (`data-glass`/`data-glow`/`data-corners`/`data-density` + `data-profile`!) | `shell_mount.ts` + `layout.css` (`.app-shell`, `.shell-workspace`, persistent `.slideover-lane`) |
| **TopBar Layout** | `components/topbar.rs`: 2-zone flex, opaque `.topbar`, `52px`, breadcrumbs | `components/shell/topbar.rs`: 3-col CSS grid (`1fr auto 1fr`), opaque `.topbar`, Mini HUD picker + overflow menu | `components/shell/topbar.rs`: 4-zone wrapping flex, appends `.it-topbar` (gets Plane 2 blur!), `height: auto` override | `views/topbar.ts`: 3-zone flex, `44px` (`--is-chrome-height`), opaque during YouTube mount |
| **Sidebar / NavRail** | `components/nav_rail.rs`: toggle inside `.nav-rail-header`, `<button>` items, `ItTooltip` when collapsed/disabled | `components/shell/sidebar.rs`: toggle in TopBar, Dioxus `<Link>`, **missing tooltip when collapsed** | `components/shell/sidebar.rs`: toggle in TopBar, Dioxus `<Link>`, `ItTooltip` when collapsed | None (Settings uses `.settings-rail`) |
| **Status Footer** | None | `components/shell/footer.rs` (self-footprint telemetry + `InfoTip`) | `components/shell/mod.rs:822-828` (storage root + version/engine/odd-lots/theme) | None |

**Root Causes Why Apps Bypassed `It*` Shell Primitives:**
1. **`ItTopBar` layout rigidity:** `idle-theme: crates/idle-theme-dioxus/src/shell.rs:94-129` hardcodes a 3-zone flex container (`center` gets `flex: 1 1 auto; justify-content: center`), which shifts the centered `Mini | Standard | Pro` pills in `idle-resource` (needs `1fr auto 1fr` CSS grid), breaks `idle-market`'s 4-zone wrapping bar, and creates empty flex spacing in `idle-sim-craft`'s 2-zone breadcrumb header.
2. **Plane 2 glass drift:** Only `idle-market` adds `.it-topbar` (receiving `.it-topbar::before` backdrop blur). `idle-sim-craft`, `idle-resource`, and `idle-sync` render opaque `var(--it-bg-surface)` bars.
3. **`ItSidebar` & `ItNavItem` rigidity:** `ItSidebar` (`shell.rs:132-164`) hardcodes the `PanelLeft` collapse toggle inside `<aside>` rather than letting apps place it in TopBar or a branded header slot. `ItNavItem` (`shell.rs:189-227`) hardcodes `<button>` instead of supporting router `<Link>` semantics (`idle-resource`, `idle-market`) and omits right-placed `ItTooltip` when `collapsed == true` (causing `idle-resource`'s collapsed sidebar icons to lose tooltips).
4. **`ItAppShell` slot gaps:** `ItAppShell` (`shell.rs:61-91`) accepts only one `strip: Option<Element>`, lacks `data-*` attribute passthrough (`data-view-mode`, `data-profile`), lacks a pre-outlet slot (`PinnedBar` / stacked alert banners), and provides no shared `Escape` priority hook.
5. **`ItStatusFooter` minor rigidity:** Unconditionally renders an empty middle `.it-footer-item` even when `center` is `None` (`shell.rs:230-258`) and lacks responsive collapse helpers for Mini HUD windows.
6. **Residual legacy `data-*` attributes in `idle-market`:** `crates/idle-market-app/src/components/shell/mod.rs:321-325` still emits unprefixed `data-glass`, `data-glow`, `data-corners`, and `data-density` alongside `ItThemeProvider`'s `data-it-*` attributes. `assets/styles/shell_sidebar.css:192-211` also duplicates `.app-shell::before` ambient glow.

### 2.3 Settings Shell & Page Headers (`0%` Adoption of `ItSettingsShell`)

| App | Settings Shell & Path | Tabs / Rail Pattern | Page Header Class Schema | Notable Drift |
| :--- | :--- | :--- | :--- | :--- |
| `idle-sim-craft` | Split across **2 disconnected routes**: `/settings` (`screens/appearance.rs`) and `/nikke/settings` (`screens/settings.rs`, 2,201 LOC) | None on `/settings`; single scroll stack | `.it-panel-head`, `.console-header`, ad-hoc `h1`/`h2` | Gear button goes to Appearance; module settings live separately behind NIKKE sidebar |
| `idle-resource` | `screens/settings/screen.rs` (83 LOC) | 8 horizontal `.it-tabs` buttons (raw markup) | `.screen-header` / `.screen-title-row` / `.screen-title` / `.screen-subtitle` | **Redundant WCAG AA badge** in `.screen-header` duplicates `ItAppearanceSettingsPanel`'s own WCAG header badge |
| `idle-market` | `screens/settings/mod.rs` (223 LOC) | 6 horizontal tabs (raw `.settings-tabs`, missing `.it-tabs`) | `.page-header` / `.page-title` / `.page-subtitle` | Stacks a separate `Display Preferences` `ItCard` (`appearance_studio_tab.rs:21-30`) above `ItAppearanceSettingsPanel` |
| `idle-sync` | `apps/idle-sync-desktop/ui/src/views/settings_shell.ts` (73 LOC) + 5 appearance TS modules (~972 LOC) | 2-pane vertical `.settings-rail` | `.settings-topbar` / `.settings-page-title` / `.settings-page-subtitle` | Hand-reimplements full 9-section Appearance panel in Vanilla TS instead of generated bridge helpers |

---

## 3. Under-Adopted Existing `It*` Primitives (Root-Cause Analysis)

| Existing Primitive | Where Bypassed (Exact Counts) | Root Cause Why Apps Bypassed It |
| :--- | :--- | :--- |
| **`ItButton` / `ItIconButton`** | `idle-market`: **0 `ItButton`**, 374 raw `.it-btn btn` (4 `ItIconButton`); `idle-resource`: **0 `ItButton`**, 149 raw `.it-btn` + 4 raw `.it-icon-btn` (8 `ItIconButton`); `idle-sim-craft`: 189 `ItButton` refs but **28 raw `button {`** (11 raw `.it-btn`); `idle-sync`: 106 `.it-btn` overridden by `.chrome-btn` | Stage 2 mechanically prepended `it-btn` without converting RSX elements. `idle-market`'s `.btn` overrides height (`min-height: max(30px, 1.95rem)`) and keeps duplicate `.btn-primary`/`.btn-danger`/`.btn-xs`/`.btn-secondary` (`assets/styles/controls_buttons.css:3-284`). `idle-sync`'s `.chrome-btn:disabled { opacity: 1 }` (`controls.css:89-103`) overrides canonical disabled opacity. `ItButton` also lacks progress-fill overlay and `<Link>` support (e.g., TopBar job pill in `idle-sim-craft`). |
| **`ItInfoTip` & `ItTooltip`** | `idle-resource`: `components/info_tip.rs` (**321 LOC**, **89 calls**); `idle-market`: `components/glossary_term.rs` (**450 LOC**, **196 calls**); `idle-sim-craft`: `components/info_tip.rs` (**38 LOC**, **28 calls**) + **51 `.tooltip-wrap-multiline`** | `ItInfoTip` (`crates/idle-theme-dioxus/src/tooltip.rs:197-254`) is **click-only** (no hover/focus trigger), accepts only plain `content: String` (no `heading`, no rich multi-section RSX body), and has no custom `trigger: Option<Element>` slot for `GlossaryTerm`'s underlined inline terms. `ItTooltip` lacks a `multiline: bool` prop, causing 51 local `.tooltip-wrap-multiline` overrides in `idle-sim-craft`. |
| **`ItSlideToConfirm`** *(CRITICAL SAFETY GAP)* | `idle-market`: `components/slide_to_confirm.rs` (**552 LOC**, **15 refs** + 195 LOC CSS) | `idle-theme-dioxus::ItSlideToConfirm` (`controls_special.rs:32-85`) is a **single-click / single-Enter stub**! It has zero pointer drag tracking, zero 92% snap-back threshold, zero sustained keyboard-hold protection, zero 2-step accessible fallback, and zero `confirmed_label` / `reset_gen` props. Adopting it today would **regress live-trading safety**. |
| **`ItSelect`** | **0 uses across 65 Dioxus `<select>`s** (`idle-resource`: 28 raw, 29 `.select-wrap`, 31 `ChevronDown`; `idle-sim-craft`: 24 raw, no chevrons, `36px` height; `idle-market`: 13 raw, 10 `.select-wrap`) + 3 raw `.select-input` in `idle-sync` | Verbose 3-field `ItSelectOption { value, label, disabled }` literals (no `::new()` constructor), wraps output in an unclassed outer `<div>` (disrupting inline flex/grid rows), and lacks a paired `ItField` label wrapper. |
| **`ItBadge` / `ItStatusDot`** | **0 Dioxus `ItBadge` uses** vs `idle-resource`: 92 `.badge-*` (incl. `.badge-info`, `.badge-muted`); `idle-market`: 401 `.badge-*` + 152 `.status-pill` + `.led`; `idle-sim-craft`: **569 `.pill`** (incl. **51 `.pill-cliff`** + 3 `.is-cliff`); `idle-sync`: 30 `.status-pill` + 1 `.role-pill` + 2 `.tile-badge` | Core crates expose helper methods returning raw `&'static str` class names (`temp_badge_class`, `badge_class`, `pill_class`). `ItBadge` (`data.rs:146-176`) also lacks `numeric: bool` (`.it-num`) and `wrap: bool` (`.badge-wrap`) props. |
| **`ItCard` / `ItKpiTile`** | **1 `ItCard` (`idle-market`)** & **0 `ItKpiTile`** across Dioxus apps vs **787 `.card`/`.card-elevated`** and **181+ KPI tiles** | `ItCard` (`containers.rs:94-142`) accepts only `heading: Option<String>` — it cannot accept `CardDragHandle`, series dots, `InfoTip`/`GlossaryTerm`, badges, or a subtitle. `ItKpiTile` lacks slots for inline status badges, footer links, or rich info tips. |
| **`ItModal` / `ItDrawer`** | **0 uses across Dioxus apps** vs 11 modal/drawer implementations (`idle-market`: `modal-backdrop` ×4, `modal-scrim` ×1, `modal-card` ×7; `idle-sim-craft`: `modal-` ×6, `drawer-` ×4) | `ItModal` (`overlays.rs:64-130`) lacks `eyebrow`/`subtitle` header slots, mount auto-focus, and global Escape priority coordination. Note: `idle-market` still carries duplicate `.modal-scrim` + `.modal-backdrop` CSS (`assets/styles/overlays_modals.css:3-21`) and a raw Unicode `↗` arrow (`components/repair_modal.rs:179`). |
| **`ItDataTable`** | **0 uses** vs **50 raw Dioxus `<table>`s** (`idle-resource`: 3 incl. `ProcessTable`; `idle-market`: 47 — 38 `.table-clean`, 10 `.data-table`) + 1 `.diag-table` in `idle-sync` | `ItTableRow.cells: Vec<String>` (`data_table.rs:46-58`) prohibits badges, progress bars, hold clocks, `GlossaryTerm`, expand toggles, and row action buttons inside cells. |
| **`ItTabBar` / `ItSegmented`** | **0 `ItTabBar`** vs 27 raw `.it-tabs` (`idle-resource`: 9, `idle-market`: 16, `idle-sim-craft`: 2; `idle-sync`: 9); **0 `ItSegmented`** vs **101 raw `.it-segmented`** (`idle-sim-craft`: 51, `idle-resource`: 23, `idle-market`: 27; `idle-sync`: 17) | Same struct-literal friction (`ItTabItem`, `ItSegmentedOption` lack `::new()` constructors) and no compact `Sm` size variant for tight toolbars/TopBars. |
| **`ItSwitch` / `ItCheckbox` / `ItSlider` / `ItInput`** | **1 `ItSwitch` (`idle-market`)**; **0 `ItCheckbox`/`ItSlider`/`ItInput`** vs 23 `toggleRow` + 8 `.pill-switch` + 3 `checkPill` (`idle-sync`), 103 raw `<input>` (`idle-sim-craft`: 23, `idle-resource`: 13, `idle-market`: 67) | Apps kept native checkboxes/ranges and hand-wrapped `.search-input`/`.text-input`/`.control-field`/`.risk-field` (`idle-market`: 35 `.control-field` + 29 `.risk-field`). `ItInput` adds an extra wrapper `<div>` even without error text. |
| **`ItDisclosure`** | **0 uses** vs **9 raw `<details>`** (`idle-sim-craft`: 4, `idle-market`: 5); `idle-sync` uses 4 `.it-disclosure` classes | `ItDisclosure` (`containers.rs:202-226`) accepts only `summary: String` — cannot hold trailing count badges or hint text (`advanced-accordion-hint`). |
| **`ItLogConsole`** | **0 uses** despite two nearly identical console screens (`idle-resource: screens/console.rs`, `idle-sim-craft: screens/console.rs`) | `ItLogConsole` (`data_media.rs:124-156`) lacks an `auto_scroll: bool` toggle, `empty: Option<Element>` slot, and custom row metadata/fields slot. |
| **`ItProgressBar` / `ItEmptyState` / `ItSpinner`** | **0 `ItProgressBar`**, **0 `ItEmptyState`**, **1 `ItSpinner`** (overridden by `.shutdown-spinner` in `idle-market: overlays_modals.css:133-140` + 5 `.btn-spinner` in `idle-sync`) | Stage 2 left existing `.progress-track`/`.ram-seg-bar`/`.core-bar-track`, 38+ `.empty-state`/`.placeholder-copy` blocks, and bespoke spinner CSS in place. |

---

## 4. Missing Composable Primitives & API Upgrades (`v0.2.0`)

### Enterprise API Discipline Rubric

Every new or upgraded primitive proposed for `v0.2.0` follows three hard rules:
1. **Anti-50-Prop Rule:** Cap components at **`<= 6–8` core props**. Prefer compound subcomponents and `Element` slots over boolean/string flag explosion.
2. **Domain Isolation:** Zero financial, hardware-telemetry, watch-party, or game-specific types/labels inside `idle-theme`.
3. **Cross-Stack Parity:** Every visual primitive pairs a canonical `idle-theme-css` recipe with matching `ts/` bridge helpers emitted by `idle-theme-check export-ts` so `idle-sync` stays 1:1.

### 4.1 Unified Configurable Tile / Card Model (`ItTile` + `ItCard` v2 + `ItKpiTile` v2)

Replaces 12+ ad-hoc tile classes across all 4 apps (`activity-stat-tile`, `indicator-tile`, `gb-pillar-tile`, `regime-sensor-tile`, `doctor-kpi-card`, `developing-setup-card`, `kpi-tile`, `perf-summary-tile`, `metric-tile`, `telemetry-card`, `info-card`, `platform-tile`).

- **`ItTile` (7 props):** `variant: ItTileVariant` (`Default | Inset | Bordered | Accent | Safe | Warn | Danger`), `interactive: bool`, `selected: bool`, `accent_bar: bool` (3px left bar for `idle-sync` peer/group colors), `onclick: Option<EventHandler<MouseEvent>>`, `class: Option<String>`, `children: Element`.
- **`ItCard` v2 (adds 2 slots, 0 bloat):** add `header: Option<Element>` (enables `CardDragHandle`, series dots, `InfoTip`/`GlossaryTerm`, eyebrow badges) and `subtitle: Option<String>` while keeping existing `heading`/`actions`/`footer` convenience props.
- **`ItKpiTile` v2 (composes `ItTile`, 8 props):** keep `label`, `value`, `delta`, `variant`, `info_tip`; add optional `badge: Option<Element>` and `footer: Option<Element>` slots so apps stop hand-rolling `.kpi-sub` and hero-value rows.
- **CSS / TS Parity:** `.it-tile` (`.is-inset`, `.is-bordered`, `.is-accent`, `.is-safe`, `.is-warn`, `.is-danger`, `.is-interactive`, `.is-selected`, `.has-accent-bar`) + `createItTile` / `createItCard` in `ts/primitives.ts`.

### 4.2 Form Field Wrapper & Control Ergonomics (`ItField`, `ItSettingRow`, `ItFormGrid`)

Standardizes `.control-field`, `.risk-field`, `.control-grid`, `.toggle-row`, and `label + info_tip + input + error` patterns across all 4 apps.

- **`ItField` (7 props):** `label: String`, `html_for: Option<String>`, `info_tip: Option<Element>`, `hint: Option<String>`, `error: Option<String>`, `class: Option<String>`, `children: Element`.
- **`ItSettingRow` (6 props):** `label: String`, `description: Option<String>`, `info_tip: Option<Element>`, `control: Element`, `class: Option<String>`, `disabled: bool`.
- **`ItFormGrid` (3 props):** `columns: ItFormColumns` (`AutoFit | Two | Three | Four`), `class: Option<String>`, `children: Element`.
- **Ergonomic Upgrades to Existing Controls:**
  - Add `ItSelectOption::new(value, label)`, `ItSegmentedOption::new(value, label)`, `ItTabItem::new(id, label)`.
  - Add `size: ItButtonSize` (`Default | Sm`) to `ItSegmented` and `ItTabBar`.
  - Omit the outer wrapper `<div>` in `ItInput`/`ItSelect`/`ItTextarea` when `error.is_none()` so flex/grid alignment matches bare controls.
- **CSS / TS Parity:** `.it-field`, `.it-field-label`, `.it-field-hint`, `.it-field-error`, `.it-setting-row`, `.it-form-grid` + `createItField` / `createItSettingRow` in `ts/primitives.ts`.

### 4.3 Page Header & Filter Toolbar (`ItPageHeader`, `ItToolbar`)

Unifies `.screen-header` (`idle-resource`), `.page-header` (`idle-market`), `.console-header`/`.it-panel-head` (`idle-sim-craft`), and `.settings-topbar`/`.home-header` (`idle-sync`), plus filter/search/action bars (`proc-toolbar`, `console-toolbar`, `gb-filter-toolbar`, `chart-toolbar`).

- **`ItPageHeader` (7 props):** `title: String`, `subtitle: Option<String>`, `badge: Option<Element>`, `info_tip: Option<Element>`, `actions: Option<Element>`, `class: Option<String>`, `eyebrow: Option<String>`.
- **`ItToolbar` (5 props):** `start: Option<Element>`, `end: Option<Element>`, `wrap: bool`, `class: Option<String>`, `children: Element`.
- **CSS / TS Parity:** `.it-page-header`, `.it-page-title-row`, `.it-page-title`, `.it-page-subtitle`, `.it-toolbar` + `createItPageHeader` in `ts/primitives.ts`.

### 4.4 Confirmation, Dialog & Safety Controls (`ItConfirmModal`, `ItInlineConfirm`, `ItModal` v2, Real `ItSlideToConfirm`)

- **Real `ItSlideToConfirm` (8 props):** Promote `idle-market`'s pure-Rust `SlideConfirmState` state machine (`crates/idle-market-app/src/components/slide_to_confirm.rs`, 552 LOC) into `idle-theme-dioxus`: pointer drag `>= 92%` threshold with snap-back, sustained keyboard hold (`Enter`/`Space`/`ArrowRight`), `Escape` cancellation with conditional `stop_propagation()`, 2-step accessible fallback (`show_keyboard_assist`), `confirmed_label: String`, `reset_gen: u64`, `variant`, `disabled`, `on_confirm`. *(Removes safety regression risk completely.)*
- **`ItInlineConfirm` (7 props):** `tone: ItAlertTone`, `message: String`, `confirm_label: String`, `cancel_label: String`, `on_confirm: EventHandler<()>`, `on_cancel: EventHandler<()>`, `class: Option<String>` — replaces ad-hoc confirm bars (`proc-confirm-banner`, `emergency-confirm-box`, `pending_wipe`, `confirm_delete_run_id`, `idle-sync` reset banner).
- **`ItConfirmModal` (8 props):** Thin composition over `ItModal` with `open`, `heading`, `body: Element`, `confirm_label`, `cancel_label`, `destructive: bool`, `on_confirm`, `on_cancel`.
- **`ItModal` v2:** Add optional `eyebrow: Option<Element>`, `subtitle: Option<String>`, and mount auto-focus (`set_focus(true)`).
- **CSS / TS Parity:** `.it-inline-confirm`, updated `.it-slide-confirm` CSS promoted from `idle-market: assets/styles/controls_slide_confirm.css`, plus `createItInlineConfirm` in `ts/primitives.ts`.

### 4.5 Composable Data Table Family (`ItTable`, `ItSortHeader`, `ItTableEmptyRow`)

Keep `ItDataTable` for simple string-cell diagnostics, and add a **composable HTML table wrapper** so rich tables in `idle-resource` (`ProcessTable`, `latency_table`), `idle-market` (47 tables with badges, hold clocks, action buttons), and `idle-sync` (`.diag-table`) adopt canonical styling immediately:

- **`ItTable` (4 props):** `sticky_header: bool`, `compact: bool`, `class: Option<String>`, `children: Element` (renders `.it-table-wrap > table.it-table`).
- **`ItSortHeader` (7 props):** `label: String`, `column_key: String`, `active_key: Option<String>`, `direction: ItSortDirection`, `numeric: bool`, `on_sort: EventHandler<String>`, `info_tip: Option<Element>` (renders `<th scope="col" aria-sort=...><button class="it-th-btn">`).
- **`ItTableEmptyRow` (3 props):** `colspan: usize`, `class: Option<String>`, `children: Element`.
- **CSS / TS Parity:** Reuses existing `.it-table-wrap`, `.it-table`, `.it-th-btn`, `.it-tr-child` (zero new CSS bloat!).

### 4.6 Chart Frame & Shared Visualization Chrome (`ItChartFrame` v2)

Separates shared visualization chrome from domain SVG drawing across `idle-sim-craft` (`screens/activity.rs`), `idle-resource` (`components/charts/render.rs`, `screens/timeline/tracks.rs`), and `idle-market` (`components/equity_chart/mod.rs`, `screens/live_market/chart_svg.rs`):

- **`ItChartFrame` v2 (7 props):** `heading: Option<String>`, `controls: Option<Element>` (timeframe buttons / overlay toggles / lock badge), `legend: Option<Element>`, `yaxis: Option<Element>`, `hover_readout: Option<Element>` (replaces plain `String` so rich multi-metric hover pills stay zero-CLS), `empty: Option<Element>`, `children: Element`.
- **Helper Subcomponents:** `ItChartLegend` (supports `solid`, `dashed`, and `tick` swatch styles + `--it-series-1..8` or custom token var) and `ItChartYAxis` (HTML Y-axis tick rail with `Sm | Md | Wd` width tiers).
- **Shared `.it-chart-*` SVG Utility Classes:** `.it-chart-gridline`, `.it-chart-line`, `.it-chart-line.is-dashed`, `.it-chart-area`, `.it-chart-crosshair`, `.it-chart-hover-dot` — all respecting `--it-chart-stroke-width` and `--it-chart-area-opacity` while keeping geometry 100% app-owned.

### 4.7 Overlay, Disclosure, Badge, Shell & Console Upgrades

- **`ItInfoTip` v2 (7 props):** Add hover + focus + click activation (matching `idle-resource` & `idle-market` UX), `heading: Option<String>`, `trigger: Option<Element>` (retires `GlossaryTerm`'s custom trigger), `body: Option<Element>` (rich multi-section RSX popovers), `placement`, `max_width_sm|md`.
- **`ItTooltip`:** Add `multiline: bool` (retires 51 `.tooltip-wrap-multiline` overrides in `idle-sim-craft`).
- **`ItDisclosure`:** Add `trailing: Option<Element>` (retires `.advanced-accordion-hint` and count badges).
- **`ItBadge`:** Add `numeric: bool` (`.it-num`) and `wrap: bool` (`.badge-wrap`).
- **`ItTopBar`:** Add `layout: ItTopBarLayout` (`FlexThree | GridCentered | Flexible`) and `glass: bool` (lets apps opt in/out consistently for gaming-safe opaque bars vs liquid chrome).
- **`ItSidebar` / `ItNavItem`:** Make collapse toggle opt-in (`show_collapse_toggle: bool`), add `header: Option<Element>` slot, add automatic right-placed `ItTooltip` on `ItNavItem` when `collapsed == true`, and add `ItNavLink` (or `onclick`/`href` slot) compatible with Dioxus Router `<Link>`.
- **`ItAppShell`:** Accept `strips: Option<Element>` (multiple stacked banners), `root_attrs` / `view_mode` passthrough, and `pre_main: Option<Element>` (`PinnedBar`).
- **`ItLogConsole` v2:** Add `auto_scroll: bool`, `empty: Option<Element>`, and optional `meta` field support.

### 4.8 Cross-Stack `ts/` Parity Bridge (`export-ts`)

Extend `idle-theme-check export-ts` to emit two small, zero-dependency, Trusted-Types-safe TypeScript modules alongside `tokens.ts`, `icons.ts`, and `theme_apply.ts`:
1. **`ts/tooltip.ts`:** Promotes `idle-sync`'s `attachItTooltip` / `setItTooltip` (129 LOC) and wires it directly into `createItThemeToggle` in `ts/theme_apply.ts`.
2. **`ts/primitives.ts`:** Factory helpers matching canonical CSS classes: `createItButton`, `createItIconButton`, `createItBadge`, `createItSwitch`, `createItCheckbox`, `createItSelect`, `createItSegmented`, `createItField`, `createItSettingRow`, `createItCard`, `createItTile`, `createItPageHeader`, `createItInlineConfirm`.

---

## 5. App-Local CSS Bloat & Redundancy Inventory (All 66 Authored Files)

### 5.1 `idle-sim-craft` — 10 Files, 2,220 LOC (Est. 880 Deletable / 1,340 Domain)

| File (`assets/styles/...`) | Total LOC | Est. Deletable | Est. Domain | Primary Redundant / Domain Contents |
| :--- | ---: | ---: | ---: | :--- |
| `app_arena.css` | 345 | 60 | 285 | Deletable: button/card/pill overrides; Domain: 5v5 arena matrix, team slot layout |
| `app_detail.css` | 90 | 15 | 75 | Deletable: pill/section chrome; Domain: Nikke detail & overload stat layout |
| `app_layout.css` | 274 | 214 | 60 | Deletable: `.card`/`.card-elevated`, `.input`/`.select`, `.pill*`, `.progress-*`, `.modal-*`, `.drawer-*`, `.alert-banner-*`, infotip/tooltip helpers; Domain: `.burst-badge`, `.step-row` |
| `app_roster.css` | 301 | 55 | 246 | Deletable: filter toolbar/badge rules; Domain: roster card grid, element/weapon tags |
| `app_shell.css` | 332 | 240 | 92 | Deletable: `.topbar`, `.nav-rail`, `.nav-item`, `.topbar .it-tooltip`, `.return-banner`; Domain: job pill progress fill, console unread dot |
| `app_telemetry.css` | 236 | 86 | 150 | Deletable: `.activity-stat-tile`, `.activity-kpi*`, `.activity-chart-frame`/legend; Domain: core bar grid, GPU/temp series styling |
| `app_timeline.css` | 237 | 35 | 202 | Deletable: modal/button spacing; Domain: 30-FPS combat scrubber, HP/Cover/Burst tracks |
| `app_tools.css` | 222 | 105 | 117 | Deletable: `.console-header`/`.console-toolbar`/`.console-viewport`/`.console-row`; Domain: `.debug-grid`, `.code-pane` |
| `app_utils.css` | 126 | 70 | 56 | Deletable: `.divider`, `.stat-kv`, `.placeholder-card`, `.pill-toggle-btn`; Domain: `.game-card-icon`, `.swap-box` |
| `domain_nikke.css` | 57 | 0 | 57 | **Keep 100%:** 21 allowlisted NIKKE semantic tokens (burst/element/OL/`--status-cliff`) |
| **Subtotal** | **2,220** | **880 (39.6%)** | **1,340 (60.4%)** | *Note: 51 `.pill-cliff`/`.is-cliff` usages; reserve `--status-cliff` for NIKKE combat cliff, align generic warnings/temps/jobs to `ItTone::Warn`.* |

### 5.2 `idle-resource` — 18 Files, 3,683 LOC (Est. 1,347 Deletable / 2,336 Domain)

| File (`assets/styles/...`) | Total LOC | Est. Deletable | Est. Domain | Primary Redundant / Domain Contents |
| :--- | ---: | ---: | ---: | :--- |
| `base.css` | 186 | 130 | 56 | Deletable: `.app-shell`, `.topbar`, `.mode-pills`, `.select-wrap`/`.select-input`/`.select-chevron`; Domain: scrollbar tweaks, 3-col Mini/Pro grid |
| `bottleneck.css` | 277 | 40 | 237 | Deletable: card/badge spacing; Domain: bottleneck verdict & correlation layout |
| `cards.css` | 190 | 140 | 50 | Deletable: `.card`, `.card-header`, `.badge*` (incl. `.badge-info`/`.badge-muted`); Domain: `.card-drag-handle`, `.series-dot-*` |
| `charts.css` | 273 | 150 | 123 | Deletable: `.kpi-strip`/`.kpi-tile`, `.chart-shell`/`.chart-legend`/`.chart-y-axis`/`.chart-hover-pill`; Domain: compact SVG heights, dropout tick |
| `cpu_memory.css` | 261 | 35 | 226 | Deletable: tile/badge wrappers; Domain: per-core bar grid, RAM segment bar |
| `disk_timeline.css` | 246 | 35 | 211 | Deletable: header/row chrome; Domain: 6-track synchronized timeline scrubber |
| `footer_infotip.css` | 137 | 95 | 42 | Deletable: `.status-footer` base, `.info-tip*` popover; Domain: self-footprint responsive hide breakpoints |
| `gpu.css` | 145 | 20 | 125 | Deletable: card/badge rules; Domain: GPU engine bars & VRAM meter |
| `network.css` | 257 | 35 | 222 | Deletable: table/toolbar rules; Domain: 5-layer network path strip, latency matrix |
| `overview_modes.css` | 112 | 15 | 97 | Deletable: toolbar spacing; Domain: Mini HUD opacity/Always-on-Top popover |
| `pinned.css` | 231 | 35 | 196 | Deletable: chip/popover base; Domain: pinned app overlay bar & quick-pin picker |
| `process_table.css` | 298 | 150 | 148 | Deletable: `.proc-toolbar`, `.search-input`, `.proc-confirm-banner`, `.proc-feedback-bar`, `.proc-table`, `.proc-action-btn`, `.proc-empty`; Domain: top-5 overview list |
| `settings_console.css` | 185 | 105 | 80 | Deletable: `.console-card`/`.console-toolbar`/`.console-log-list`/`.console-log-row`; Domain: card-order & tray-slot config rows |
| `settings_controls.css` | 110 | **110** | 0 | **100% Deletable:** `.settings-tabs`, `.control-grid`/`.control-field`, plus **42 LOC dead pre-migration `.swatch-*` rules (`L69-110`)** |
| `sidebar_layout.css` | 149 | 105 | 44 | Deletable: `.sidebar`, `.nav-link`, `.screen-header`/`.screen-title*`; Domain: Mini/Pro `.dashboard-grid` breakpoints |
| `taskbar_preview.css` | 235 | 0 | 235 | **Keep 100%:** Native Win32 taskbar strip live preview widget |
| `taskbar_settings.css` | 169 | 22 | 147 | Deletable: field/row chrome; Domain: taskbar strip placement & metric controls |
| `topbar_nav.css` | 222 | 125 | 97 | Deletable: `.mini-nav-item`, `.topbar-overflow-*` base; Domain: Mini HUD `340×360` breakpoints |
| **Subtotal** | **3,683** | **1,347 (36.6%)** | **2,336 (63.4%)** | *Note: `0` `backdrop-filter`, `0` `!important`, `0` legacy `data-*` attrs.* |

### 5.3 `idle-market` — 24 Files, 5,653 LOC (Est. 2,158 Deletable / 3,495 Domain)

| File (`assets/styles/...`) | Total LOC | Est. Deletable | Est. Domain | Primary Redundant / Domain Contents |
| :--- | ---: | ---: | ---: | :--- |
| `base_layout.css` | 309 | 95 | 214 | Deletable: `.page-header`, `.indicator-tile`, `:focus-visible`; Domain: candle wick/body, shock pulse, equity legend |
| `base_sectors_conviction.css` | 305 | 40 | 265 | Deletable: tile/badge wrappers; Domain: 11-sector strength radar & conviction meters |
| `base_widgets.css` | 300 | 65 | 235 | Deletable: strip/button chrome; Domain: pre-market readiness & cockpit widgets |
| `cards_tables.css` | 319 | 265 | 54 | Deletable: `.status-pill`, `.led`, duplicate `.card`, `.table-clean`, `.data-table`, `.badge*`, `.empty-state`; Domain: `.report-modal-card`, `.regime-sensor-grid` |
| `controls_buttons.css` | 284 | 264 | 20 | Deletable: `.btn`/`.btn-*`, `.select-wrap`/`.select-input`, `.control-grid`/`.control-field`, `.search-input`, `.risk-field`, `.btn-xs`/`.btn-secondary`; Domain: `.short-sym-row` |
| `controls_slide_confirm.css` | 195 | **195** | 0 | **100% Deletable:** `.glass-segmented` & `.slide-confirm-*` promoted directly to `idle-theme` |
| `overlays_glossary.css` | 100 | 80 | 20 | Deletable: `.glossary-popover*` base -> `ItInfoTip` v2; Domain: `.glossary-trigger` dotted underline |
| `overlays_modals.css` | 300 | 215 | 85 | Deletable: **duplicate `.modal-scrim` + `.modal-backdrop` (`L3-21`)**, `.modal-card`/`.modal-header`/`.modal-footer`, `.shutdown-spinner` (overrides `ItSpinner`); Domain: repair/live-unlock/bundle body layout |
| `overlays_onboarding.css` | 144 | 35 | 109 | Deletable: modal/step button chrome; Domain: onboarding wizard layout |
| `screen_charts_canvas.css` | 261 | 45 | 216 | Deletable: toolbar/badge helpers; Domain: candlestick/volume/Bollinger SVG canvas |
| `screen_charts_watchlist.css` | 196 | 35 | 161 | Deletable: row/input chrome; Domain: watchlist sparklines & symbol rows |
| `screen_flight.css` | 118 | 20 | 98 | Deletable: table/filter helpers; Domain: flight recorder & tax-lot panels |
| `screen_intel_research.css` | 324 | 50 | 274 | Deletable: card/badge rules; Domain: AI research wave cards |
| `screen_intel_verdicts.css` | 318 | 55 | 263 | Deletable: `.gb-filter-toolbar`, `.gb-empty-lane`; Domain: 4-lane verdict cards |
| `screen_lab_replay.css` | 176 | 25 | 151 | Deletable: progress/card chrome; Domain: replay launcher & scrubber |
| `screen_lab_wfo_doctor.css` | 286 | 55 | 231 | Deletable: `.lab-subtabs`, `.doctor-kpi-*`, **4 `!important` overrides on `.wfo-axis-*` (`L59-67`)**; Domain: WFO heatmap grid |
| `screen_overview_cockpit.css` | 188 | 40 | 148 | Deletable: tile/badge wrappers; Domain: dual-engine cockpit grid |
| `screen_overview_equity_chart.css` | 301 | 65 | 236 | Deletable: `.eq-chart-shell`/grid/y-axis/gridline/crosshair chrome; Domain: 3-series equity curve & shock bands |
| `screen_overview_story.css` | 182 | 30 | 152 | Deletable: card/item helpers; Domain: daily story briefing feed |
| `screen_risk.css` | 167 | 25 | 142 | Deletable: field/card spacing; Domain: RiskGovernor & graduation matrix |
| `screen_settings.css` | 133 | 109 | 24 | Deletable: `.settings-tabs`, `.tech-details`, `.advanced-accordion`; Domain: `.settings-page-wrap` width override |
| `shell_popovers.css` | 228 | 75 | 153 | Deletable: live/paused/sample banners, `.it-popover` base; Domain: feed/weather/emergency diagnostic grids |
| `shell_sidebar.css` | 294 | 145 | 149 | Deletable: `.shell-body`, `.nav-link`, `.catchup-banner`, `.tray-hint-banner`, **duplicate `.app-shell::before` ambient glow (`L192-211`)**; Domain: catch-up HUD progress detail |
| `shell_topbar.css` | 225 | 130 | 95 | Deletable: `.topbar` zones, `.mode-switcher`, `.dual-profile-switcher` segmented dupes; Domain: live-armed pulsing strip |
| **Subtotal** | **5,653** | **2,158 (38.2%)** | **3,495 (61.8%)** | *Note: `0` `backdrop-filter`, `4` `!important`, legacy unprefixed `data-*` attrs in `shell/mod.rs:321-325`.* |

### 5.4 `idle-sync` — 14 Authored Files, 3,340 LOC (Est. 1,340 Deletable / 2,000 Domain)

*(Excludes 2 `@generated` files: `theme/idle-theme.css` at 3,158 LOC and `theme/idle-theme-toast.css` at 1,252 LOC = 4,410 generated LOC.)*

| File (`apps/idle-sync-desktop/ui/src/...`) | Total LOC | Est. Deletable | Est. Domain | Primary Redundant / Domain Contents |
| :--- | ---: | ---: | ---: | :--- |
| `animations.css` | 105 | 25 | 80 | Deletable: spinner/pulse dupes; Domain: radar wave & toast entrance keyframes |
| `browse_strip.css` | 187 | 35 | 152 | Deletable: strip base; **Keep:** 4 `backdrop-filter: none` gaming-safe overrides while YouTube WebView is mounted (`L171-187`) |
| `chrome.css` | 329 | 220 | 109 | Deletable: `.topbar`, `.chrome-btn`, `.status-pill`, `.yt-tab-pill` base; Domain: `.instance-pill`, responsive `.resource-pill` |
| `components.css` | 299 | 130 | 169 | Deletable: `.color-picker`/`.cp-*` duplicate picker; Domain: 2×2 toast corner monitor grid, peer tile accent bars |
| `controls.css` | 315 | 260 | 55 | Deletable: tactile focus/press, `.pill-switch`, `.check-pill`, `.btn-spinner`, **`.chrome-btn:disabled { opacity: 1 }` override (`L89-103`)**; Domain: `.peer-avatar`, `.alias-editor` |
| `inbox.css` | 296 | 50 | 246 | Deletable: card/badge/button chrome; Domain: video inbox cards & unread accent bar |
| `layout.css` | 348 | 120 | 228 | Deletable: `.info-card`, `.stat-row`, `.toggle-row`, `.text-input`/`.select-input`, `.muted-note`; Domain: multi-WebView shell, Home platform grid |
| `queue.css` | 325 | 45 | 280 | Deletable: row/button chrome; Domain: drag-reorder Up-Next video queue |
| `settings.css` | 257 | 170 | 87 | Deletable: `.settings-shell`/rail/tabs, `.card`, `.control-grid`/`.control-field`, `.choice-pill`, `.perf-summary-*`, `.diag-table`; Domain: radar pairing code digits & `.preview-series-bars` |
| `settings_toasts.css` | 109 | 15 | 94 | Deletable: row chrome; Domain: toast alert rule matrix |
| `slideover.css` | 287 | 95 | 192 | Deletable: `.segmented-control`, `.metric-tile`, `.presence-dot`, `.role-pill`, `.telemetry-card`; Domain: docked 340px push drawer & metronome LED |
| `stream.css` | 278 | 35 | 243 | Deletable: chip/badge chrome; Domain: active stream session card & sync controls |
| `toast.css` | 194 | 139 | 55 | Deletable: base toast card/button/countdown duplicating `idle-theme-toast.css`; Domain: `WS_EX_NOACTIVATE` transparent window reset & 120×68 thumbnail slot |
| `tokens.css` | 11 | 1 | 10 | **Keep:** 6 allowlisted `--is-*` layout geometry variables |
| **Subtotal** | **3,340** | **1,340 (40.1%)** | **2,000 (59.9%)** | *Note: `0` `!important`; 4 justified gaming-safe `backdrop-filter: none` rules.* |

---

## 6. Prioritized Roadmap (`v0.2.0` Waves), Guardrail Enhancements & Non-Goals

### 6.1 Tier 1 — High-Impact Quick Wins (Immediate Cohesion)

| Item | Target | Impact | Effort | Key Outcome |
| :--- | :--- | :--- | :--- | :--- |
| **T1.1** Theme quick-toggle parity | `idle-theme` (`ts/theme_apply.ts`), `idle-sync`, `idle-sim-craft`, `idle-market` | High | Small | Wire `attachItTooltip` into `createItThemeToggle`, add toggle to `idle-sync` TopBar (`views/topbar.ts`), standardize `ItButtonSize::Sm` in `idle-sim-craft`, drop manual `kind` override in `idle-market` |
| **T1.2** Real `ItSlideToConfirm` safety engine | `idle-theme-dioxus` + `idle-market` | **Critical** | Medium | Promote `SlideConfirmState` (92% drag, keyboard hold, 2-step fallback, `reset_gen`) and retire 552 LOC Rust + 195 LOC CSS in `idle-market` |
| **T1.3** `ItInfoTip` v2 + `ItTooltip` `multiline` | `idle-theme-dioxus` + all 3 Dioxus apps | High | Medium | Hover/focus/click + `heading` + `trigger`/`body` slots retire `idle-resource` `info_tip.rs` (321 LOC), `idle-market` `glossary_term.rs` (450 LOC), `idle-sim-craft` `info_tip.rs` (38 LOC), and 51 `.tooltip-wrap-multiline` overrides |
| **T1.4** Immediate hygiene & bug cleanup | `idle-resource`, `idle-market`, `idle-sync` | Medium | Small | Delete 42 LOC dead `.swatch-*` (`idle-resource: settings_controls.css`), duplicate `.modal-scrim` + `.shutdown-spinner` + raw `↗` + legacy `data-*` attrs (`idle-market`), redundant WCAG badge in `idle-resource` Settings header, `.chrome-btn:disabled` override (`idle-sync`), add collapsed sidebar tooltips (`idle-resource`) |

### 6.2 Tier 2 — Core Composable Component Upgrades (`v0.2.0` Waves 2A–2D)

| Wave | Scope (`idle-theme` Additions/Upgrades) | Prop Budget Discipline | Est. Consumer CSS Reduction |
| :--- | :--- | :--- | :--- |
| **Wave 2A** Containers & Forms | `ItTile`, `ItCard` v2 (`header`, `subtitle`), `ItKpiTile` v2 (`badge`, `footer`), `ItField`, `ItSettingRow`, `ItFormGrid`, `ItSelect`/`ItSegmented`/`ItTabBar` `::new()` & `Sm`, `ItBadge` `numeric`/`wrap`, `ItDisclosure` `trailing` | Every primitive `<= 8` props; compound slots over booleans | ~1,800 LOC (cards, tiles, selects, pills, form rows) |
| **Wave 2B** Shell, Headers & Dialogs | `ItPageHeader`, `ItToolbar`, `ItTopBar` (`layout`, `glass`), `ItSidebar` (`show_collapse_toggle`, `header`), `ItNavItem` (collapsed tooltip + router-link), `ItAppShell` (`strips`, `pre_main`), `ItModal` v2, `ItConfirmModal`, `ItInlineConfirm` | `ItPageHeader` (7), `ItToolbar` (5), `ItInlineConfirm` (7), `ItConfirmModal` (8) | ~1,600 LOC (headers, topbars, sidebars, modals, confirm bars) |
| **Wave 2C** Data, Charts & Console | `ItTable`, `ItSortHeader`, `ItTableEmptyRow`, `ItChartFrame` v2 (`controls`, `Element` slots), `ItChartLegend`, `ItChartYAxis`, shared `.it-chart-*` SVG utilities, `ItLogConsole` v2 (`auto_scroll`, `empty`) | `ItTable` (4), `ItSortHeader` (7), `ItTableEmptyRow` (3), `ItChartFrame` v2 (7) | ~900 LOC (tables, chart chrome, duplicate consoles) |
| **Wave 2D** Cross-Stack TS Bridge | `idle-theme-check export-ts` -> `ts/tooltip.ts` + `ts/primitives.ts`; migrate `idle-sync` `dom.ts` and `views/settings_*` to canonical factories | Trusted-Types-safe (`createElement`/`textContent` only), zero npm deps | ~1,000+ LOC CSS + TS duplication in `idle-sync` |

### 6.3 Tier 3 — Optional `idle-theme-check` Advisory Rules & Long-Tail CSS Trim

Consider adding opt-in **Warning**-level rules in `idle-theme-check` after Tier 2 ships (never breaking `v0.1.x` consumers retroactively):
- **`IT013` (`no-stacked-legacy-btn-classes`):** Flag `class="it-btn btn ..."` stacked button aliases so apps migrate cleanly to `ItButton` / pure `.it-btn`.
- **`IT014` (`no-app-local-overlay-reimplementation`):** Flag new app-local `.modal-scrim`, `.modal-backdrop`, `.info-tip-popover`, or `.slide-confirm-track` CSS definitions outside `idle-theme`.
- **`IT015` (`no-unwrapped-select`):** Flag bare `<select>` elements missing `.it-select-wrap` / `ItSelect` custom chevron pairing.
- **`IT016` (`no-legacy-data-theme-attrs`):** Flag unprefixed `data-glass`/`data-glow`/`data-corners`/`data-density` attributes duplicating `data-it-*`.
- **`IT017` (`canonical-theme-toggle`):** Advisory warning when a consumer TopBar lacks `ItThemeToggle` / `createItThemeToggle` (would catch drift like `idle-sync`).

**Progressive Authored CSS Targets (Post-Tier 2):**
- `idle-sim-craft`: `2,220` → **`~1,340 LOC`** (-39.6%)
- `idle-resource`: `3,683` → **`~2,336 LOC`** (-36.6%)
- `idle-market`: `5,653` → **`~3,495 LOC`** (-38.2%)
- `idle-sync`: `3,340` → **`~2,000 LOC`** (-40.1%)
- **Fleet Total:** `14,896` → **`~9,171 LOC`** (**-5,725 LOC / -38.4%**)

### 6.4 Explicit Non-Goals — Keep App-Local

To prevent over-abstraction and mega-components, the following remain **explicitly app-owned**:
- **Domain SVG Geometry:** Candlestick/volume/Bollinger canvas (`idle-market: screen_charts_canvas.css`, `chart_svg.rs`), 3-series equity curve + shock bands (`idle-market: equity_chart/`), 6-track synchronized resource timeline (`idle-resource: timeline/tracks.rs`), and 30-FPS combat HP/Cover/Burst scrubber (`idle-sim-craft: timeline_modal.rs`).
- **Domain Semantic Tokens:** `idle-sim-craft: assets/styles/domain_nikke.css` (21 NIKKE tokens), plus app-specific `--series-*` aliases injected via `SeriesNamespace`.
- **OS-Native & Multi-WebView Infrastructure:** `idle-resource` Win32 GDI/SDF tray & layered taskbar strips (`taskbar_preview.css`), `idle-sync` Tauri multi-WebView host geometry (`--is-*` vars), gaming-safe `backdrop-filter: none` overrides during YouTube playback, and YouTube JS bridge scripts.
- **Domain-Specific Workflows & Layouts:** 5v5 NIKKE arena matrix/roster cards, WFO Sharpe heatmap grid, guided broker repair/live-unlock wizard copy, onboarding wizard flows, and drag-reorder Up-Next video queue / inbox cards.
- **Brand Assets:** `.ico`, `.png`, `bull_mark_128.png`, `nikke.svg`, dynamic tray bitmaps, and `toolbar_icon_data_uri()`.
