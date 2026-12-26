# 003 — Canonical Component, Icon, Settings & Studio Catalog (`idle-theme`)

- **Phase:** Phase 1 — Architecture, Token/Density Guidelines, and Canonical Component & Icon Specification
- **Status:** Finalized (Phase 1 Review Decisions Locked; Ready for Phase 2 Execution)
- **Evidence Base:** `docs/spec/000-ecosystem-audit.md` and `docs/spec/000-ecosystem-inventory.json` *(local-only audit artifacts; gitignored from the public repository)*
- **Companion Specs:** [001-architecture.md](./001-architecture.md) · [002-tokens-density-guidelines.md](./002-tokens-density-guidelines.md)

---

## 1. Unified Monochrome SVG Icon Standard (`idle-theme-icons`)

### 1.1 Canonical SVG Geometry & Optical Size Contract

Zero external icon crates (`lucide`, `phosphor`, `dioxus-free-icons`, npm packages) and zero emojis, Unicode arrows, or ASCII punctuation symbols as UI icons.

| Attribute | Locked Specification | Rationale |
| :--- | :--- | :--- |
| **`viewBox`** | `"0 0 24 24"` | Matches `idle-resource` and `idle-sync` majority; cleanly scales down to `14px`/`16px` without sub-pixel mush. |
| **Safe Drawing Grid** | `2px` inner margin (`[2, 22] × [2, 22]`) | Prevents clipping of round caps and strokes at `14px`–`16px`. |
| **`fill` / `stroke`** | `fill="none" stroke="currentColor"` | Inherits exact foreground & WCAG-hardened state color (`fill="currentColor"` permitted ONLY for solid semantic micro-shapes such as `StatusDot`, `Play`, `DragGrip` dots). |
| **`stroke-width`** | `"1.75"` | Balanced optical crispness between `idle-market`'s `1.6` (at 16px) and `idle-resource`'s `1.8` (at 24px); `non-scaling-stroke` NOT used so weight scales harmoniously. |
| **`stroke-linecap` / `linejoin`** | `"round"` / `"round"` | Consistent geometric friendliness across all 4 apps. |
| **Optical Size Tokens** | `IconSize::Xs = 14px` (`--it-icon-xs`) · `IconSize::Sm = 16px` (`--it-icon-sm`, default) · `IconSize::Md = 20px` (`--it-icon-md`) · `IconSize::Lg = 24px` (`--it-icon-lg`) | Standardizes sizes; buttons use `Sm` (`16px`), dense `24px` icon buttons use `Xs` (`14px`), nav/headers use `Sm`/`Md`, empty states/tiles use `Lg` (`24px`). |
| **CSS Class** | `.it-icon` (`display: inline-block; flex: none; vertical-align: middle;`) | Prevents flex shrinking inside buttons and nav items. |
| **Rust API** | `#[non_exhaustive] pub enum IconId`, `pub fn spec(self) -> IconSpec`, `pub fn render_svg(self, size: IconSize, aria_label: Option<&str>) -> String` | Pure Rust, zero deps; Dioxus wraps via `<ItIcon id=IconId::Settings size=IconSize::Sm />`; `idle-sync` receives Trusted-Types-safe `createItIcon(id, size, ariaLabel)` via `export-ts`. |
| **Accessibility (ARIA)** | Decorative (next to visible label): `aria-hidden="true" focusable="false"`. Standalone icon button: button carries `aria-label="..."` + SVG stays `aria-hidden="true"`. Standalone meaningful indicator: `role="img" aria-label="..."`. | Strict Single-Tooltip compliance (zero native `title` attr on `<svg>`). |

### 1.2 Explicit Out-of-Scope Brand Assets Boundary

App logos, favicons, window icons, system-tray composite bitmaps, and game emblems are **brand assets**, NOT UI icons. They remain **app-owned outside `idle-theme-icons`**:
- `idle-market`: `bull_master.png`, `idle-market.ico`, `app_*.png`, `tray_*.png`, `bull_mark_128.png`
- `idle-resource`: `app_icon.ico`, `app_icon_rgba.bin`, dynamic GDI/SDF sensor `HICON` & taskbar strip paints
- `idle-sync`: `32x32.png`, `128x128.png`, `icon.ico`
- `idle-sim-craft`: `app_icon.ico`, `app_icon_*.png`, `toolbar_48x48.png`, `favicon*`, `assets/icons/games/nikke.svg`

### 1.3 Complete 36-Group Semantic Icon Reconciliation Matrix

Every single one of the **36 semantic action groups** from `000-ecosystem-inventory.json` (including all **22 conflicting groups**) is accounted for below:

| # | Audited Group Name | Phase 0 Status | Canonical `IconId`(s) | Visual Glyph Spec (`24×24`, `stroke 1.75`) | ARIA Label Rule | Migration Mapping (`market` / `resource` / `sync` / `sim-craft`) |
| :-: | :--- | :---: | :--- | :--- | :--- | :--- |
| 1 | `settings` | **CONFLICTING** | `IconId::Settings` | 8-tooth gear cog outline + inner circle (`r=3`) | `"Settings"` | Replaces: 16px SVG / 24px spoke SVG / `⚙` / `⚙` |
| 2 | `theme_toggle` | **CONFLICTING** | `IconId::Sun`, `IconId::Moon` (`ItThemeToggle` / `createItThemeToggle`) | Sun: circle (`r=4`) + 8 rays; Moon: single-path crescent | `"Switch to light theme"` / `"Switch to dark theme"` | Replaces: `☀`/`☾` / text button / *(new option)* / `☀`/`🌙` emoji (icon-only enforced by `IT006`; never text-only `"Light"`/`"Dark"` buttons) |
| 3 | `sidebar_toggle` | **CONFLICTING** | `IconId::PanelLeft` | Rounded window frame + vertical left rail divider | `"Toggle sidebar"` (`aria-expanded`) | Replaces: `<`/`>` / 24px window+rail SVG / *(n/a)* / `⇄` |
| 4 | `close_dismiss` | **CONFLICTING** | `IconId::Close` | Crisp diagonal `X` (`6,6 → 18,18`, `18,6 → 6,18`) | `"Close"` / `"Dismiss"` | Replaces: `×` / `×` / `×` / `✕` |
| 5 | `info_help` | **CONFLICTING** | `IconId::Info` | Circle (`r=9`) + centered stem & dot `i` | `"More information"` (opens `ItInfoTip`) | Replaces: `?` in 14px / `i` in 18px / native `title` / italic `i` in 16px |
| 6 | `search_browse` | **CONFLICTING** | `IconId::Search` | Circle (`r=7`) + diagonal handle | `"Search"` / `"Browse"` | Replaces: 16px lens SVG / *(n/a)* / `🔍` emoji / *(n/a)* |
| 7 | `refresh_reload` | Consistent | `IconId::Refresh` | Circular arrow (`270°` arc + chevron head) | `"Refresh"` / `"Reload"` | Replaces: `↻` / *(available)* / `↻` / `↻` |
| 8 | `play_resume` | Consistent | `IconId::Play` | Rounded right triangle (`fill="currentColor"`) | `"Play"` / `"Resume"` | Replaces: `▶` / *(available)* / `▶` & 18px fallback SVG / `▶` |
| 9 | `pause` | Single-app | `IconId::Pause` | Two rounded vertical bars | `"Pause"` | Replaces: *(n/a)* / text `"Pause"` / *(n/a)* / `⏸` |
| 10 | `stop_cancel` | Single-app | `IconId::Stop` | Rounded square (`6×6` inset, `fill="currentColor"`) | `"Stop"` | Replaces: *(n/a)* / *(n/a)* / *(n/a)* / `■` & `✕` (use `Stop` for halt, `Close` for dismiss) |
| 11 | `navigate_home_overview` | **CONFLICTING** | `IconId::LayoutGrid`, `IconId::Home` | `LayoutGrid`: 2×2 rounded squares (`Overview`); `Home`: peaked house (`Home`) | `"Overview"` / `"Home"` | Replaces: 4-box bento SVG → `LayoutGrid` / 2×2 SVG → `LayoutGrid` / `← Home` → `ArrowLeft` or `Home` / `🏠` emoji → `Home` |
| 12 | `navigate_back_forward` | **CONFLICTING** | `IconId::ArrowLeft`, `IconId::ArrowRight`, `IconId::ChevronLeft`, `IconId::ChevronRight` | Arrows for links/relock/steppers; Chevrons for browser Back/Forward history | `"Back"` / `"Forward"` / descriptive label | Replaces: `←`/`→` / `→` / `←` & `‹`/`›` / `←`/`→` |
| 13 | `expand_collapse_chevron` | **CONFLICTING** | `IconId::ChevronDown`, `IconId::ChevronUp`, `IconId::ChevronRight` | Clean `90°` chevrons (animate `rotate(90deg)` or swap variant) | `"Expand"` / `"Collapse"` (`aria-expanded`) | Replaces: `▾`/`▴` / `▸`/`▾` / `▾`/`•••` / native `<details>` marker |
| 14 | `overflow_more` | **CONFLICTING** | `IconId::MoreHorizontal` | Three filled horizontal circles (`r=1.5`) | `"More actions"` | Replaces: *(n/a)* / `⋯` / `•••` / *(n/a)* |
| 15 | `reorder_drag_arrows` | **CONFLICTING** | `IconId::GripVertical`, `IconId::ArrowUp`, `IconId::ArrowDown`, `IconId::ArrowLeftRight` | `GripVertical`: 2×3 dot grid (`fill="currentColor"`); arrows for move/swap | `"Drag to reorder"` / `"Move up"` / `"Move down"` / `"Swap"` | Replaces: *(n/a)* / 10×14 SVG + `↑`/`↓` / `⋮⋮` + `↑`/`↓` / `↑`/`↓` + `⇄`/`↔` |
| 16 | `add_pin_create` | **CONFLICTING** | `IconId::Plus`, `IconId::Pin` | `Plus`: symmetric cross; `Pin`: angled pushpin outline | `"Add"` / `"Pin"` | Replaces: *(n/a)* / `+` / `+` / `+` & `📌` emoji |
| 17 | `decrement_increment` | **CONFLICTING** | `IconId::Minus`, `IconId::Plus` | Horizontal bar / symmetric cross | `"Decrease"` / `"Increase"` | Replaces: `−`/`+` / `−`/`+` / *(n/a)* / `−`/`+` and ASCII `-`/`+` |
| 18 | `confirm_check` | Consistent | `IconId::Check` | Crisp checkmark (`5,12 → 10,17 → 19,7`) | Decorative next to label or `"Confirmed"` | Replaces: `✓` / text / `✓` / `✓` |
| 19 | `warning_alert` | **CONFLICTING** | `IconId::AlertTriangle` | Rounded triangle + exclamation bar/dot | `"Warning"` | Replaces: `⚠` / *(available)* / ASCII `!` / `⚠` |
| 20 | `error_danger` | **CONFLICTING** | `IconId::AlertCircle` | Circle (`r=9`) + exclamation bar/dot (`XCircle` for halted) | `"Error"` | Replaces: chart diamond stays data-viz / CSS dot / *(n/a)* / `✕` |
| 21 | `external_link` | Single-app | `IconId::ExternalLink` | Open square + northeast arrow | `"Opens in external browser"` | Replaces: `↗` / *(n/a)* / *(n/a)* / *(n/a)* |
| 22 | `favorite_star` | Partial | `IconId::Star`, `IconId::StarFilled` | 5-point star outline / filled | `"Favorite"` (`aria-pressed`) | Replaces: *(n/a)* / *(n/a)* / `★`/`☆` / `★` |
| 23 | `copy_clipboard` | **CONFLICTING** | `IconId::Copy` | Overlapping rounded rectangles (swap to `Check` on copied!) | `"Copy to clipboard"` | Replaces: `✓` confirm / text `"Copied!"` / *(n/a)* / `📋` emoji |
| 24 | `delete_clear` | **CONFLICTING** | `IconId::Trash` | Trash can lid + vertical slats (use `Close` only for dismiss/unpin) | `"Delete"` / `"Clear"` | Replaces: `×` (unwatch stays `Close`) / `×` (unpin stays `Close`) / `×` (remove) / `🗑` emoji |
| 25 | `save_export_import` | Single-app | `IconId::Save`, `IconId::FolderOpen`, `IconId::Download`, `IconId::Upload` | Floppy outline, open folder, tray+down arrow, tray+up arrow | `"Save"` / `"Open folder"` / `"Export"` / `"Import"` | Replaces: *(n/a)* / *(n/a)* / *(n/a)* / `💾`/`📁`/`⬇`/`⬆` emojis |
| 26 | `console_terminal` | **CONFLICTING** | `IconId::Terminal` | Rounded box + `>_` prompt | `"Console"` | Replaces: *(n/a)* / 24px box `>_` SVG / *(n/a)* / text `>_` |
| 27 | `activity_telemetry` | **CONFLICTING** | `IconId::Activity`, `IconId::Thermometer`, `IconId::Zap` | ECG pulse waveform, thermometer, lightning bolt | `"Activity"` / `"Temperature"` / `"Hardware acceleration"` | Replaces: list+dot SVG → `Activity` / ECG SVG → `Activity` / CSS pill / `⚡` & `🌡` emojis |
| 28 | `lab_experiments` | **CONFLICTING** | `IconId::Flask`, `IconId::Users`, `IconId::Swords`, `IconId::Crosshair`, `IconId::Brain`, `IconId::Trophy`, `IconId::Dice`, `IconId::BarChart`, `IconId::LineChart`, `IconId::ScrollText`, `IconId::Repeat` | Crisp monochrome line icons unifying all lab & strategy metaphors | Route/action label | Replaces: 16px flask SVG → `Flask` / *(n/a)* / *(n/a)* / `🧪👥⚔🎯🧠🏆🎲📊📈📜🔁` emojis |
| 29 | `safety_shield` | **CONFLICTING** | `IconId::ShieldCheck`, `IconId::Lock`, `IconId::KeyRound` | Shield + checkmark, padlock, key | `"Safety"` / `"Authentication"` | Replaces: 16px shield SVG → `ShieldCheck` / *(n/a)* / *(n/a)* / `🛡`/`🔐` emojis |
| 30 | `send_share` | Single-app | `IconId::Send` | Angled paper plane | `"Send"` | Replaces: *(n/a)* / *(n/a)* / 16px paper-plane SVG / *(n/a)* |
| 31 | `inbox_notifications` | Single-app | `IconId::Mail` | Rounded envelope with V-flap | `"Inbox"` | Replaces: *(n/a)* / *(n/a)* / `✉` / *(n/a)* |
| 32 | `sort_direction` | Single-app | `IconId::ChevronUp`, `IconId::ChevronDown`, `IconId::ChevronsUpDown` | Stacked chevrons for unsorted; single chevron for asc/desc | `aria-sort="ascending\|descending\|none"` on `<th>` | Replaces: *(n/a)* / `▲`/`▼` / *(n/a)* / *(n/a)* |
| 33 | `status_presence_dot` | **PARTIAL** | CSS `.it-dot` *(not SVG)* | Pure CSS circle `8px` (`6px` compact), semantic modifiers `.is-safe\|warn\|danger\|info\|muted`, optional `.is-pulse` | Decorative or paired with text status (`sr-only` if solo) | Replaces: `.led` (7px) / `6/7/8px` dots / `6/7/8/10px` dots / `●`/`○` + `7px` dot |
| 34 | `loading_spinner` | **CONFLICTING** | CSS `.it-spinner` + `IconId::Loader` | Standardized sizes: `sm 14px` (button), `md 20px` (inline), `lg 32px` (overlay); `prefers-reduced-motion` pauses rotation | `role="status" aria-label="Loading"` | Replaces: 34px shutdown spinner / *(n/a)* / 11px btn spinner + radar/metronome stay domain CSS / text swap (`idle-sync` 450ms `PLAY_AT` countdown ring stays domain SVG) |
| 35 | `hardware_monitors` | Single-app | `IconId::Cpu`, `IconId::Memory`, `IconId::Gpu`, `IconId::Network`, `IconId::HardDrive`, `IconId::ListTree`, `IconId::TrendingUp`, `IconId::Tv`, `IconId::Layers` | Unified `24×24` line glyphs ported from `idle-resource` + `idle-market` market trend + `idle-sync` stream/layers | Nav label | Replaces: `market` trend SVG → `TrendingUp` / 6 `resource` SVGs / `sync` YouTube & Layers SVGs / *(n/a)* |
| 36 | `app_branding_tray` | Consistent | **App-Owned (Out of Scope)** | Binary `.ico`, `.png`, `rgba.bin`, dynamic GDI/SDF `HICON`, `bull_mark_128.png`, `nikke.svg` | App name | Stays in each consuming app's `assets/icons/` directory (NOT in `idle-theme-icons`). |

*(Total groups accounted for: **36 / 36**; all **22 conflicting groups** explicitly resolved.)*

---

## 2. Canonical Component Catalog (All 35 Audited `component_type`s)

### 2.1 Master 35-Row Reconciliation Index

Every unique `component_type` from `000-ecosystem-inventory.json` (35 total across 88 audited instances) is mapped explicitly:

| # | Audited `component_type` | Category | Canonical Component / Target | Disposition | Consuming Apps |
| :-: | :--- | :--- | :--- | :--- | :--- |
| 1 | `top_bar` | App Shell | `ItTopBar` (`.it-topbar`) | **Standardized** | All 4 |
| 2 | `sidebar` | App Shell | `ItSidebar` (`.it-sidebar`) | **Standardized** | `market`, `resource`, `sim-craft`, `sync` (Settings) |
| 3 | `status_footer` | App Shell | `ItStatusFooter` (`.it-footer`) | **Standardized** (optional slot) | `market`, `resource` |
| 4 | `contextual_strip` | App Shell | `ItContextualStrip` (`.it-strip`) | **Standardized** | `sync` (pairing/waiting/browse), `market`, `sim-craft` (return) |
| 5 | `split_pane` | App Shell | `ItSplitPane` (`.it-split-pane`) | **Standardized** | `market`, `resource`, `sim-craft` |
| 6 | `settings_shell` | App Shell | `ItSettingsShell` (`.it-settings-shell`) | **Standardized** (2-pane rail or tabs) | All 4 |
| 7 | `system_tray` | App Shell | **OS-Native (App-Owned)** | **App-Domain / OS-Native** (reads `idle-theme-core` sRGB/RGBA) | `market`, `resource` (+ taskbar strips), `sync` |
| 8 | `media_viewport` | App Shell | **App-Domain WebView Container** | **App-Domain Composition** (uses `--is-*` layout vars + `Crisp` blur rule) | `sync` (YouTube child WebViews) |
| 9 | `card` | Containers | `ItCard` (`.it-card`) | **Consolidated** (merges elevated/hero/surface) | All 4 |
| 10 | `kpi_tile` | Containers | `ItKpiTile` (`.it-kpi`) | **Consolidated** (merges 12+ tile variants) | All 4 |
| 11 | `collapsible_section` | Containers | `ItDisclosure` (`.it-disclosure`) | **Standardized** (semantic `<details>` + accordion) | `market`, `resource`, `sync`, `sim-craft` |
| 12 | `tab_bar` | Containers | `ItTabBar` (`.it-tabs`) | **Consolidated** (pill/underline/rail variants) | All 4 |
| 13 | `button` | Actions & Controls | `ItButton` (`.it-btn`), `ItIconButton` (`.it-icon-btn`) & `ItThemeToggle` | **Consolidated** (eliminates 9 heights, `is-*/btn-*` dupes & text-only theme toggles) | All 4 |
| 14 | `segmented_control` | Actions & Controls | `ItSegmented` (`.it-segmented`) | **Consolidated** (merges mode pills, share toggle, tabs) | All 4 |
| 15 | `toggle_switch` | Actions & Controls | `ItSwitch` (`.it-switch`) | **Modernized** (elevates `idle-sync` pill switch ecosystem-wide) | All 4 |
| 16 | `checkbox` | Actions & Controls | `ItCheckbox` (`.it-checkbox`) | **Modernized** (replaces raw native browser checkboxes) | All 4 |
| 17 | `radio_card` | Actions & Controls | `ItRadioCard` (`.it-radio-card`) | **Standardized** (`role="radiogroup"` / `role="radio"`) | `market` (onboarding), Settings profiles |
| 18 | `text_input` | Actions & Controls | `ItInput` (`.it-input`) & `ItTextarea` (`.it-textarea`) | **Consolidated** (merges 5+ input classes to exact button height) | All 4 |
| 19 | `select_dropdown` | Actions & Controls | `ItSelect` (`.it-select-wrap` + `IconId::ChevronDown`) | **Standardized** (every select gets custom chevron) | All 4 |
| 20 | `range_slider` | Actions & Controls | `ItSlider` (`.it-slider`) | **Modernized** (styled track/thumb replacing native chrome) | `resource`, `sync`, `sim-craft` |
| 21 | `checkbox_slider` | Actions & Controls | *Merged → `ItCheckbox` + `ItSlider`* | **Consolidated/Merged** (`idle-sim-craft` unstyled native pair) | `sim-craft` |
| 22 | `slider_confirm` | Actions & Controls | `ItSlideToConfirm` (`.it-slide-confirm`) | **Standardized** (high-stakes drag/keyboard-hold confirmation) | `market` (Live arm/kill), reusable for destructive ops |
| 23 | `color_picker` | Actions & Controls | `ItColorPicker` (`.it-color-picker`) | **Standardized** (11 swatches + hex input + WCAG readout) | `market`, `resource`, `sync`, `sim-craft` |
| 24 | `data_table` | Data & Media | `ItDataTable` (`.it-table`) | **Standardized** (sortable, expandable child rows, density-aware) | `market`, `resource`, `sync` |
| 25 | `badge_pill` | Data & Media | `ItBadge` (`.it-badge`) & `.it-dot` | **Consolidated** (adds missing `muted`/`info` variants) | All 4 |
| 26 | `progress_bar` | Data & Media | `ItProgressBar` (`.it-progress`) | **Consolidated** (unified `sm 4px`/`md 8px`/`lg 12px` + segmented) | `market`, `resource`, `sim-craft` |
| 27 | `chart_svg` | Data & Media | `ItChartFrame` (`.it-chart-frame`) + **App-Domain SVG** | **App-Domain Composition** (frame/legend/hover-pill shared; chart geometry app-owned) | `market`, `resource`, `sim-craft` |
| 28 | `log_console` | Data & Media | `ItLogConsole` (`.it-console`) | **Standardized** (severity badges, `column-reverse` auto-scroll) | `resource`, `sim-craft` (+ `market` feeds) |
| 29 | `queue_inbox_list` | Data & Media | **App-Domain Composition** (uses `ItCard`, `ItBadge`, `IconId::GripVertical`) | **App-Domain Composition** (video thumbnail/drag-reorder queue & inbox) | `sync` |
| 30 | `modal` | Feedback & Overlays | `ItModal` (`.it-modal-backdrop`, `.it-modal`) | **Consolidated** (eliminates `.modal-scrim` dupe + `sm/md/lg/xl` sizes) | `market`, `sim-craft` (reusable by all) |
| 31 | `slideover_drawer` | Feedback & Overlays | `ItDrawer` (`.it-drawer`, `.is-push` / `.is-overlay`) | **Standardized** (supports `sync` zero-overlap push & `sim-craft` overlay) | `sync`, `sim-craft` |
| 32 | `popover_tooltip` | Feedback & Overlays | `ItInfoTip` (`.it-infotip`) & `ItPopover` (`.it-popover`) | **Standardized** (`position: fixed`, viewport-clamped, Single-Tooltip) | All 4 (modernizes `sync` native `title`) |
| 33 | `toast` | Feedback & Overlays | `ItToast` (`.it-toast`) + `toast.css` | **Standardized** (in-window stack + `sync` `WS_EX_NOACTIVATE` window CSS) | `sync`, reusable by `market`/`resource`/`sim-craft` |
| 34 | `banner` | Feedback & Overlays | `ItBanner` (`.it-banner`) | **Consolidated** (replaces 18+ ad-hoc banner classes) | All 4 |
| 35 | `empty_loading_state` | Feedback & Overlays | `ItEmptyState` (`.it-empty`), `ItSpinner` (`.it-spinner`), `ItSkeleton` (`.it-skeleton`) | **Modernized** (adds subtle opt-in skeleton shimmer, unifies spinner sizes) | All 4 |

*(Note: Native OS window titlebars are **not** replaced in Phase 1–4; all 4 apps use native OS titlebars, optionally themed via `DWMWA_USE_IMMERSIVE_DARK_MODE`.)*

---

### 2.2 Detailed Component Specifications by Category

Every component adheres to these universal baselines unless noted:
- **States:** `default`, `hover`, `active`, `focus-visible` (uses `--it-focus-ring`), `disabled` (`opacity: 0.48; cursor: not-allowed; pointer-events: none` — NEVER overridden by later stylesheets, fixing `idle-sync`'s `chrome.css` bug!), and `loading` (`aria-busy="true"` + `ItSpinner`).
- **Tooltip & Parity:** Zero native HTML `title` attributes; standalone icon buttons require `aria-label`.

#### Category A — App Shell

| Component | CSS Contract | Props / Variants / States | Comfortable / Compact Sizing | Keyboard & ARIA | Apps & Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`ItTopBar`** | `.it-topbar`, `.it-topbar-zone` (`start`/`center`/`end`) | `sticky`, `glass_leaf` (`::before` Plane 2 blur when `Liquid`), `compact_zone` | `52px` (`pad: 0 16px`) / `44px` (`pad: 0 12px`), `gap: 8px` | `<header role="banner">`; landmark clean | All 4. Consolidates 4-zone, 3-col, 2-zone topbars. `idle-sync` applies `data-it-density="compact"`. |
| **`ItSidebar`** | `.it-sidebar`, `.it-nav-group`, `.it-nav-item`, `.it-nav-divider` | `collapsed: bool`, `groups`, `footer_slot`, `glass_leaf` (`::before` Plane 2) | Expanded `216px` / `188px`; Collapsed `60px` / `52px`; item `36px` / `30px` | `<nav aria-label="Primary">`, `aria-current="page"`, collapse toggle `aria-expanded` | `market`, `resource`, `sim-craft`, `sync` (Settings rail). Icon-only collapsed items show `ItInfoTip` on hover/focus. |
| **`ItStatusFooter`** | `.it-footer`, `.it-footer-item` | `start_slot`, `center_slot`, `end_slot` | `28px` / `24px`, `font-size: --it-text-xs`, `.it-num` | `<footer role="contentinfo">` | `market`, `resource` (optional; omitted in `sync`/`sim-craft`). |
| **`ItContextualStrip`** | `.it-strip` (`.is-accent\|safe\|warn\|danger`) | `variant`, `leading_icon: Option<IconId>`, `actions_slot` | `40px` (`pad: 0 12px`) / `36px` (`pad: 0 10px`) | `role="region"` or `role="status"` when live | `sync` (`pairing`/`waiting`/`browse`), `sim-craft` (`.return-banner`), `market` (active mode strips). |
| **`ItSplitPane`** | `.it-split-pane` (`.is-master-detail\|equal\|aside-right`) | `breakpoint_px`, `min_aside_w` | `gap: --it-page-gap` (`16px` / `12px`); stacks to 1-col below breakpoint | Logical reading order | `market`, `resource`, `sim-craft` (`ai_debugger`). |
| **`ItSettingsShell`** | `.it-settings-shell`, `.it-settings-rail`, `.it-settings-stack` | `layout`: `VerticalRail` (default) \| `HorizontalTabs`; `max_content_w: 960px` | Rail `216px` / `188px`; stack `gap: --it-page-gap` | `role="tablist"` + Arrow Up/Down or Left/Right | All 4 (standardizes `idle-sync`'s vertical rail + `market`/`resource` tabbed views; gives `sim-craft` top-level `/settings`). |
| **`system_tray` (OS-Native)** | *(None — Win32 / `tray-icon`)* | Reads `ResolvedTheme` RGB/RGBA | App-owned (`16..=32px` `HICON`; taskbar `28..=96` DPI px) | OS native tray menu | `market`, `resource` (pure-Rust GDI/SDF), `sync`. |
| **`media_viewport` (Domain)** | App-owned `--is-*` rect container | `player` / `browse` / `fullscreen` | Zero blur on mounted media container (`GlassIntensity::Crisp` default) | Trusted-Types isolated external WebView | `sync` only. |

#### Category B — Containers

| Component | CSS Contract | Props / Variants / States | Comfortable / Compact Sizing | Keyboard & ARIA | Apps & Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`ItCard`** | `.it-card`, `.it-card-head`, `.it-card-title`, `.it-card-body`, `.it-card-foot` | `variant`: `Default` \| `Elevated` \| `Hero` \| `Dashed` \| `Accent`; `interactive`, `dragging` | `pad: 16px` / `12px`; `gap: 12px` / `8px`; `radius: --it-radius-lg` (`margin: 0` on head!) | `<section>` with heading (`<h2>`/`<h3>`); `tabindex="0"` only if `interactive` | All 4. Plane 1 — **zero `backdrop-filter`**. |
| **`ItKpiTile`** | `.it-kpi`, `.it-kpi-label`, `.it-kpi-value`, `.it-kpi-delta` | `variant`: `Default` (quiet `--it-bg-inset`) \| `Bordered` \| `Safe` \| `Warn` \| `Danger`; optional `info_tip` | `pad: 12px 14px` / `8px 10px`; value `.it-num` | Optional `<dl>`/`<dt>`/`<dd>` or `aria-label` | All 4. Consolidates 12+ disparate KPI/stat/meter tile classes. |
| **`ItDisclosure`** | `.it-disclosure`, `.it-disclosure-summary`, `.it-disclosure-body` | `open: bool`, `variant`: `Subtle` \| `Card` \| `InlineRow` | Summary `pad: 10px 12px` / `8px 10px`; `IconId::ChevronRight` rotates `90°` when `[open]` | Native `<details>/<summary>` (Space/Enter free) | All 4. Zero JS needed. |
| **`ItTabBar`** | `.it-tabs`, `.it-tab` (`.is-active`) | `variant`: `Underline` \| `Pill` \| `Rail`; optional `count_badge`, `icon: Option<IconId>` | Item `h: 34px` (`pad: 0 12px`) / `28px` (`pad: 0 10px`); `gap: 4px` | `role="tablist"`, `role="tab"`, `aria-selected`, roving `tabindex`, Arrow keys | All 4. Consolidates 6+ `idle-market`, `resource`, `sim-craft` tab styles. |

#### Category C — Actions & Controls

| Component | CSS Contract | Props / Variants / States | Comfortable / Compact Sizing | Keyboard & ARIA | Apps & Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`ItButton`** | `.it-btn` (`.is-primary\|danger\|warn\|safe\|ghost\|active\|sm\|loading`) | `variant`, `size`: `Default` \| `Sm`, `leading_icon`, `trailing_icon`, `loading`, `disabled` | Default `34px` (`0 14px`) / `28px` (`0 10px`); Sm `28px` (`0 10px`) / `24px` (`0 8px`); `gap: 8px` / `6px` | Native `<button type="button">`; `aria-busy` when loading; `aria-pressed` when toggle | All 4. Eliminates duplicate `.is-primary`/`.btn-primary`, `.btn-xs` bug, and missing `resource` classes. |
| **`ItIconButton`** | `.it-icon-btn` (`.is-sm\|ghost\|danger\|active`) | `icon: IconId`, `aria_label: String` (**required!**), `tooltip: Option<String>`, `size` | Default `34×34px` / `28×28px`; Sm `28×28px` / `24×24px` | Required `aria-label`; NO HTML `title`; optional `ItInfoTip` wrapper | All 4. Strict `1:1` square (`aspect-ratio: 1; flex: none`). |
| **`ItThemeToggle`** | `.it-icon-btn` + `.it-tooltip-wrap` / `.it-tooltip` (TS: `createItThemeToggle`) | `kind: Option<ThemeKind>`, `variant`: `Default` \| `Ghost`, `size`: `Default` \| `Sm`, `show_tooltip`, `on_toggle` | Default `34×34px` / `28×28px`; Sm `28×28px` / `24×24px` | Auto `IconId::Sun`/`Moon` + `"Switch to light theme"` / `"Switch to dark theme"` `aria-label` + Single-Tooltip; no `title` | All 4. Canonical icon-only light/dark toggle enforced by `IT006` (never text-only `"Light"`/`"Dark"` buttons). |
| **`ItSegmented`** | `.it-segmented`, `.it-segmented-btn` (`.is-active`) | `options`, `value`, `size`: `Default` \| `Sm`, `full_width` | Track `pad: 3px`, inner btn `28px` / `22px` (`outer 34px` / `28px`), pill radius | `role="radiogroup"` or `role="group"`, `aria-checked`/`aria-pressed` | All 4. Merges `.glass-segmented`, `.mode-pills`, `.segmented-control`, `.yt-tab-pill`. |
| **`ItSwitch`** | `.it-switch`, `.it-switch-track`, `.it-switch-thumb` | `checked: bool`, `label`, `description`, `disabled` | Track `36×20px` pill, thumb `14×14px` (`+16px` slide) | `<button role="switch" aria-checked="...">` or sr-only checkbox; Space/Enter toggles | All 4. Modernizes `idle-sync`'s pill switch across all 4 apps. |
| **`ItCheckbox`** | `.it-checkbox`, `.it-checkbox-box` | `checked: bool`, `indeterminate: bool`, `label`, `disabled` | Box `18×18px` (`--it-radius-xs`), hit row `min-h: 28px`, `gap: 8px` | Native `<input type="checkbox">` visually skinned (100% native Space/label) | All 4. Replaces unstyled native browser checkboxes. |
| **`ItRadioCard`** | `.it-radio-card` (`.is-selected\|locked`) | `selected: bool`, `title`, `description`, `badge`, `disabled` | `pad: 14px 16px` / `10px 12px`, `radius: --it-radius-md` | `role="radiogroup"` / `role="radio"` / `aria-checked` | `market` onboarding, profile selectors. |
| **`ItInput` / `ItTextarea`** | `.it-input`, `.it-input-wrap`, `.it-textarea` | `input_type` (`text`/`search`/`number`/`password`), `leading_icon`, `trailing_slot`, `error` | Height **`34px`** (`0 12px`) / **`28px`** (`0 10px`); textarea `min-h: 84px`, `pad: 10px 12px` | Paired `<label for="...">`, `aria-invalid`, `aria-describedby` for error | All 4. Guarantees exact height parity with `ItButton`. |
| **`ItSelect`** | `.it-select-wrap`, `.it-select`, `.it-select-chevron` | `options`, `value`, `disabled`, `error` | Height **`34px`** (`0 30px 0 12px`) / **`28px`** (`0 26px 0 10px`); `IconId::ChevronDown` | Native `<select>` (`appearance: none`) + pointer-events-none chevron SVG | All 4. Fixes bare selects missing chevrons (`idle-market` `flight_recorder`). |
| **`ItSlider`** | `.it-slider`, `.it-slider-row` | `min`, `max`, `step`, `value`, `unit_label`, `disabled` | Track `4px` pill, thumb `16×16px` (`--it-accent-primary`), hit height `28px` | Native `<input type="range">` styled via pseudo-elements; Arrow/Home/End free | `resource`, `sync`, `sim-craft`. Replaces unstyled browser sliders. |
| **`ItSlideToConfirm`** | `.it-slide-confirm`, `.it-slide-thumb` | `label`, `variant`: `Default` \| `Danger`, `threshold: 0.92`, `on_confirm`, `disabled` | Track `44px` (`radius: pill`), thumb `36×36px`, `IconId::ArrowRight` → `IconId::Check` | Pointer drag + keyboard Space/Enter hold (`role="slider"` or `aria-label` instructions) | `market` (Live Unlock / emergency ops), reusable for irreversible actions. |
| **`ItColorPicker`** | `.it-color-picker`, `.it-swatch-grid`, `.it-swatch-btn`, `.it-color-hex` | `swatches: 11`, `selected_swatch_id`, `custom_hex`, `contrast_meter`, `compact` | Swatch `28×28px` (default) / `22×22px` (compact); `color-input 28×24px` | `role="radiogroup"`, swatch `aria-label="Electric Teal"`, `aria-checked`, live AA/AAA badge | All 4. Unifies `market`/`resource`/`sync` swatch pickers + adds to `sim-craft`. |

#### Category D — Data & Media

| Component | CSS Contract | Props / Variants / States | Comfortable / Compact Sizing | Keyboard & ARIA | Apps & Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`ItDataTable`** | `.it-table-wrap`, `.it-table`, `.it-th-btn`, `.it-tr-child` | `columns` (sortable), `rows`, `expandable_groups`, `empty_slot`, `sticky_header` | Row `38px` (`8px 12px`) / `30px` (`5px 10px`); child indent `24px`; `.it-num` right-align | `<table>`, `scope="col"`, `aria-sort`, expand btn `aria-expanded` | `market` (gains sort!), `resource` (`ProcessTable`), `sync` (`diag-table`). |
| **`ItBadge`** | `.it-badge` (`.is-neutral\|accent\|safe\|warn\|danger\|info\|muted\|pulse`) | `tone`, `leading_dot`, `leading_icon`, `uppercase` | `pad: 2px 8px` / `1px 6px`, `font-size: --it-text-xs`, pill radius | Text-bearing (`role="status"` if live-updating) | All 4. Adds missing `resource` `.badge-info` & `.badge-muted`; fixes dupe `.meta-tier-badge`. |
| **`ItProgressBar`** | `.it-progress`, `.it-progress-fill`, `.it-progress-seg` | `value_pct` (`0..=100`), `segments` (multi-segment RAM), `size`: `Sm(4px)` \| `Md(8px)` \| `Lg(12px)`, `tone` | Pill radius; smooth width transition (`--it-ease-med`) | `role="progressbar"`, `aria-valuemin/max/valuenow` | `market` (5→1), `resource` (5→1), `sim-craft` (5→1). |
| **`ItChartFrame`** *(+ Domain SVG)* | `.it-chart-frame`, `.it-chart-yaxis`, `.it-chart-legend`, `.it-chart-hover-pill` | `title`, `legend_items`, `hover_readout`, `empty_slot`, `height_px` | Header `gap: 8px`; hover pill `position: absolute` (zero CLS!) | Inner `<svg data-it-chart="true" role="img" aria-label="...">` | `market` (equity/candle), `resource` (scrolling/timeline), `sim-craft` (telemetry/30-FPS). Series colors strictly `--it-series-1..8` or domain namespace. |
| **`ItLogConsole`** | `.it-console`, `.it-console-toolbar`, `.it-console-list`, `.it-console-row` | `entries`, `auto_scroll` (`column-reverse`), `severity_filter`, `search`, `copy_btn` | `min-h: 360px`, row `font-mono --it-text-xs`, `gap: 8px`, 4-col (3-col `<=760px`) | `role="log" aria-live="off"` (paused) / `"polite"` (optional) | `resource`, `sim-craft` (and `market` audit feeds). |
| **`queue_inbox_list` (Domain)** | Composes `.it-card`, `.it-badge`, `.it-icon-btn`, `IconId::GripVertical` | Drag reorder (`z-index: --it-z-raised`), unread `3px` bar, thumbnail slot | `idle-sync` Compact drawer card `pad: 8px`, `gap: 8px` | Pointer + Arrow Up/Down button reorder fallback | `sync` domain composition. |

#### Category E — Feedback & Overlays

| Component | CSS Contract | Props / Variants / States | Comfortable / Compact Sizing | Keyboard & ARIA | Apps & Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`ItModal`** | `.it-modal-backdrop`, `.it-modal` (`.is-sm\|md\|lg\|xl`) | `open`, `title`, `size`: `Sm(480)` \| `Md(640)` \| `Lg(840)` \| `Xl(1040)`, `on_close`, `footer_slot`, `dismiss_on_scrim` | `pad: 20px 24px` / `16px 20px`; `radius: --it-radius-lg`; `z: --it-z-modal` (`80`); opaque `--it-bg-elevated` (no nested blur!) | `role="dialog" aria-modal="true" aria-labelledby`, `Escape` closes, focus trap & return focus | `market` (merges `.modal-scrim`/`.modal-backdrop`), `sim-craft` (fixes inline width overrides), reusable by `resource`/`sync`. |
| **`ItDrawer`** | `.it-drawer`, `.it-drawer-backdrop`, `.it-drawer-head`, `.it-drawer-body` | `mode`: `Push` (zero-overlap) \| `Overlay` (with scrim); `side`: `Right` \| `Left`; `width_px` | Default `340px` (push) / `420px` (overlay); `body pad: 12px`; `z: --it-z-drawer` (`55`) | `role="complementary"` (push) or `role="dialog"` (overlay); `Escape` closes | `sync` (`Push`, `340px` coupled to `--is-slideover-width`), `sim-craft` (`Overlay`). |
| **`ItInfoTip` & `ItPopover`** | `.it-infotip-btn`, `.it-infotip-popover`, `.it-popover` | `content` (text or RSX), `placement`: `Auto` (viewport-clamped `position: fixed`), `max_w: 320px` | Trigger hit `24×24px` (`IconId::Info` `14px`); popover `pad: 10px 12px`; `z: --it-z-popover` (`120`); Plane 2 leaf blur allowed | `aria-expanded`, `Escape` dismisses, hover+focus+click safe; **enforces Single-Tooltip** | All 4 (merges `GlossaryTerm` & `InfoTip`; upgrades `sync` from native `title`). |
| **`ItToast`** | `.it-toast-stack`, `.it-toast`, `.it-toast-progress` | `tone`: `Info` \| `Safe` \| `Warn` \| `Danger`; `title`, `body`, `thumb_slot`, `actions`, `ttl_ms` | `w: 360px`, `pad: 12px`, `3px` countdown bar; `z: --it-z-toast` (`160`) | `role="status"` (`aria-live="polite"`) or `role="alert"` (`Danger`) | `sync` (`toast.html` via generated `idle-theme-toast.css` in `WS_EX_NOACTIVATE` windows) + in-window stack for `market`/`resource`/`sim-craft`. |
| **`ItBanner`** | `.it-banner` (`.is-info\|safe\|warn\|danger`) | `variant`, `icon`, `title`, `body`, `actions_slot`, `dismissible` | `pad: 10px 14px` / `8px 12px`; `radius: --it-radius-md`; `gap: 10px` | `role="status"` or `role="alert"` (`Danger`) | All 4 (consolidates 18+ banner classes). |
| **`ItEmptyState` / `ItSpinner` / `ItSkeleton`** | `.it-empty`, `.it-spinner` (`.is-sm\|md\|lg`), `.it-skeleton` | Empty: `icon: IconId`, `title`, `description`, `cta_slot`. Spinner: `14`/`20`/`32px`. Skeleton: `width`, `height`, `circle` | Empty `pad: 24px 16px` / `16px 12px`, dashed `--it-border-default`; Skeleton subtle opacity pulse (disabled under `prefers-reduced-motion`) | Spinner: `role="status" aria-label="Loading"`; Skeleton: `aria-hidden="true"` | All 4. Unifies 11px/34px spinners and adds opt-in loading skeletons. |

---

## 3. Canonical Drop-In Theme & Appearance Settings Panel (`ItAppearanceSettingsPanel`)

Replaces the 3 divergent settings pages (`idle-market` 6-tab, `idle-resource` 8-tab, `idle-sync` 2-col rail) and upgrades `idle-sim-craft`'s binary Dark/Light toggle into a single cohesive drop-in panel (`idle_theme_dioxus::ItAppearanceSettingsPanel`, plus identical layout/classes in `idle-sync` via `SETTINGS_PANEL_CSS` + `tokens.ts` + `icons.ts`).

### 3.1 Section Layout (Single Scroll Stack, `max-width: 960px`, `gap: --it-page-gap`)

1. **Header & Action Bar**
   - Title `"Appearance & Theme"` + live WCAG header pill (`ItBadge`: e.g., `"AAA 9.4:1"` / `"LOW 3.8:1"` with `IconId::Check` or `IconId::AlertTriangle`).
   - Right-aligned `"Reset to App Defaults"` `ItButton` (ghost, confirms inline without blocking modal — adopted from `idle-market`, filling the gap in `idle-resource` & `idle-sync`).
2. **Optional Multi-Profile Switcher Slot** *(rendered only when `AppThemeDefaults.supports_dual_profile == true`, i.e., `idle-market`)*
   - `ItSegmented`: `Standard` \| `KIT (31d)` + `"Swap Themes"` `ItButton` + distinct-theme invariant status note (`enforce_distinct_profile_themes()`).
3. **Live Inline Preview Strip (`.it-preview-scope`)** *(merges `idle-market`'s mini-shell + `idle-resource`'s 4-series SVG preview)*
   - Scoped with active preview `data-it-*` attributes so users can preview any theme/glass/density **live** (even opposite polarity!).
   - Left half: Mini mock shell (mini topbar, KPI tile with `.it-num`, primary/danger buttons, `ItBadge` pills, `ItSwitch`).
   - Right half: `360×72` 4-series SVG chart reflecting `--it-series-1..4`, `--it-chart-stroke-width`, and `--it-chart-area-opacity`.
4. **Appearance Mode Row**
   - `ItSegmented`: `Dark` \| `Light` \| `Follow Windows` (showing live detected OS polarity badge when `Follow Windows` is active).
5. **Theme Grid (Grouped `Dark (10)` and `Light (6)` + `Custom (N)`)**
   - Responsive `repeat(auto-fill, minmax(176px, 1fr))` grid, `gap: --it-space-3`.
   - Each card renders real-palette live mini-preview: canvas bg strip, surface header bar, 5 color swatch dots (`accent_primary`, `accent_secondary`, `status_safe`, `status_warn`, `status_danger`), theme name, active checkmark (`IconId::Check`), and `DARK` / `LIGHT` / `CUSTOM` / `In use by ...` `ItBadge`.
6. **Accent Swatch Picker + Live 2-Part WCAG Contrast Meter**
   - `"Theme Default"` chip + **11 polarity-aware curated swatch buttons** (retaining both `mint-frost` and `lime-spark`!) displaying polarity-matched dot color.
   - Custom Hex `<input type="color">` + hex `ItInput` (`accent_override`) + `"Clear"` button.
   - Live 2-part meter (`Surface vs Accent` + `Button Ink vs Accent`) showing exact `X.X:1` ratio, `AAA` / `AA` / `LOW` grade, and inline `ItBanner` warning when ratio `< 4.5:1`.
7. **Material, Glow, Corners, Density & Typography Grid** (2-column responsive `.it-card` grid)
   - **Glass Intensity:** `ItSegmented` (`Liquid` \| `Subtle` \| `Crisp`) with an explicit `(App default)` pill indicator on the consuming app's `AppThemeDefaults.glass` (e.g., `Liquid` in `idle-market`, `Crisp` in `idle-sync`/`idle-resource`/`idle-sim-craft`). Includes short note on `prefers-reduced-transparency` and 0px blur gaming-safety.
   - **Ambient Glow:** `ItSegmented` (`Off` \| `Subtle` \| `Vivid`).
   - **Corner Style:** `ItSegmented` (`Sharp` \| `Modern` \| `Soft`).
   - **Density:** `ItSegmented` (`Comfortable` \| `Compact`).
   - **UI Font Scale:** `−` `ItIconButton` + `ItSlider` (`85%..=135%`, `1%` steps) + preset readout / `ItSelect` (`85/90/.../135%`) + `+` `ItIconButton`.
8. **Chart & OLED Vibe Tweaks Row**
   - `Chart Series Mode`: `Multi-Color` \| `Monochrome`
   - `Line Stroke`: `Crisp (1.5px)` \| `Bold (2.5px)`
   - `Area Fill`: `Off (0%)` \| `Subtle (16%)` \| `Vibrant (28%)`
   - `OLED Pure Black (#000000 canvas on Dark)`: `ItSwitch`
9. **Custom Theme Studio (20-Slot Editor)**
   - Actions toolbar: `Duplicate as Custom`, `Import JSON`, `Export JSON` (copies to clipboard with `IconId::Copy` → `IconId::Check` + readonly JSON box), `Delete Custom` (2-step inline confirm banner—zero blocking modals).
   - 5 grouped collapsible `ItDisclosure` sections (`Surfaces [4]`, `Text [3]`, `Accents [2]`, `Status [3]`, `Chart Series [8]` with domain-friendly labels via `SeriesNamespace`), disabled read-only on built-in themes until duplicated.

### 3.2 `idle-sim-craft` Phased Mount Point
- **Phase 4 PR #1 (Drop-In):** Replace Card 4's binary `"Toggle Dark / Light Theme"` button inside `/nikke/settings` (`screens/settings.rs`) with `ItAppearanceSettingsPanel` wrapped in an `ItCard`.
- **Phase 4 PR #2 (Architectural Target):** Add top-level `/settings` route (`ItSettingsShell` with tabs `Appearance` | `Platform Runtime` | `NIKKE Module`) and rewire TopBar's global `IconId::Settings` button to `/settings` (updating Axum SPA fallback to include `/settings`, `/activity`, `/console`).

### 3.3 `idle-sync` TypeScript Parity
`idle-sync` renders the exact same 9 sections using the generated `idle-theme.css` (`SETTINGS_PANEL_CSS`), `tokens.ts` (all 16 themes & 11 swatches), `icons.ts` (Trusted-Types-safe `createItIcon`), and `theme_types.ts` (`AccentContrastMeter`), persisting through `updateThemeConfig` IPC and refreshing both `"shell"` and `"toast-*"` windows.

---

## 4. `idle-theme-studio` Interactive Workbench UX Specification

`crates/idle-theme-studio` is a native Dioxus `0.7.10` desktop app (`features = ["desktop"]`) that **100% dogfoods `idle-theme-dioxus`, `idle-theme-core`, `idle-theme-css`, `idle-theme-icons`, and `idle-theme-check` (lib)**—no parallel custom CSS or non-canonical icons allowed.

### 4.1 Workbench Layout & 7-View Navigation

Uses `ItTopBar` (`Compact` or `Comfortable` switcher + Simulated App selector + Overlay Inspector toggle + Quick Dark/Light `IconId::Sun`/`Moon`) + collapsible `ItSidebar` with **7 views**:

| # | View | Icon (`IconId`) | Primary Purpose |
| :-: | :--- | :--- | :--- |
| 1 | **Overview & Tokens** | `LayoutGrid` | Live browsable tables of every `--it-*` token (color swatches, typography specimens, spacing bars, radius boxes, shadow tiers, motion preview, z-index stack) with one-click copy `var(--it-*)`. |
| 2 | **Theme Editor** | `Sliders` / `Settings` | Interactive 20-slot live palette editor (`Duplicate`, `Edit`, `Import/Export JSON`, `Save` directly back to JSON definition / Rust palette snippet), live WCAG AA/AAA contrast matrix across `bg_canvas`, `bg_surface`, `bg_elevated`, and `accent_ink` (flagging every pair `< 4.5:1` / `< 7.0:1`). |
| 3 | **Component Gallery** | `Layers` | Interactive catalog of all canonical `It*` primitives organized by the 5 categories, with **live state matrix** (`Default`, `Hover`, `Active`, `Focus`, `Disabled`, `Loading`), variant switchers, and copyable RSX/HTML snippets. |
| 4 | **Icon Browser** | `Search` | Instant fuzzy search + category filter across every `IconId`, live rendering at `14px` / `16px` / `20px` / `24px` optical sizes on light/dark checker surfaces, ARIA hint display, and **one-click copy** of `IconId::Variant` (Rust) or slug (TS). |
| 5 | **Density & Layout Lab** | `PanelLeft` | **Side-by-side split comparison** rendering identical mock workspace panes (TopBar + Sidebar + KPI row + Toolbar + `ItDataTable` + `ItCard` + Form) in `Comfortable` (left) vs `Compact` (right), plus **Visual Box-Model / Spacing Overlay Inspector** toggle. |
| 6 | **Settings Panel Preview** | `Home` | Hosts the real `ItAppearanceSettingsPanel` with a **Simulated App Profile** dropdown (`idle-market` Liquid + dual-profile, `idle-resource` Crisp + telemetry labels, `idle-sync` Crisp + media-bar preview, `idle-sim-craft` Crisp + NIKKE preview) to verify every consumer mode interactively. |
| 7 | **Guardrail Contract Inspector** | `ShieldCheck` | Displays live `idle-theme-check` manifest summary (`ai/manifest.json`), `IT001`–`IT012` rule table, interactive **folder linter runner** (point at any app repo to inspect violations in-app), and copyable `[IDLE-THEME PROPOSAL]` template. |

### 4.2 Signature Interactive Capabilities

1. **Visual Spacing & Padding Overlay Inspector (Toggle in TopBar):**
   - Adds `data-it-debug-spacing="true"` to the inspected preview canvas, rendering subtle color-coded translucent box-model guides around `ItCard`, `ItButton`, `ItInput`, `ItTopBar`, `ItSidebar`, and `ItDataTable`:
     - Margin bands (`--it-status-warn` tint)
     - Padding bands (`--it-status-safe` tint)
     - Flex/Grid gaps (`--it-accent-secondary` dashed guide)
     - Exact pixel + token badge on hover (e.g., `pad: 16px (--it-card-pad)`, `h: 34px (--it-control-h)`).
2. **Real-Time WCAG Contrast Badges:**
   - Every theme card and edited slot displays computed `contrast_ratio()` updated instantaneously with zero lag (`< 0.1ms` pure Rust math): `AAA` (`>= 7.0`), `AA` (`>= 4.5`), `AA-Lg` (`>= 3.0`), `FAIL` (`< 3.0`).
3. **Direct Export / Save Back to `idle-theme` Token Files:**
   - Buttons in `Theme Editor`:
     - **Copy JSON** (`ThemeDefinition::to_json_pretty()`) for sharing or dropping into `<data_root>/themes/<id>.json`.
     - **Copy Rust Snippet** (formats a clean `palettes_dark.rs` / `palettes_light.rs` `ThemePalette { ... }` struct literal ready to paste into `idle-theme-core`).
     - **Save Custom Draft** (persists to local studio drafts dir via native `rfd` save dialog or user config path; never silently overwrites built-in repo files without explicit user save target).
4. **Live `GlassIntensity` & Reduced-Motion / Transparency Simulators:**
   - Toggle checkboxes in the Studio toolbar to simulate `prefers-reduced-transparency` and `prefers-reduced-motion` without modifying OS settings, visually confirming graceful fallback to `Crisp` opaque surfaces and `0ms` transitions.
