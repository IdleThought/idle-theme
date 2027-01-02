# idle-theme AI UI Contract

- Version: `0.3.0` | MSRV: `1.95` | Edition: `2024` | Generator: `idle-theme-check export-contract`
- Machine catalog: `ai/manifest.json` (`16` themes, `11` swatches, `102` icons / `37` groups, `180` vars, `451` classes).

## Top 10 Non-Negotiable UI Rules

1. Use only `--it-*` CSS tokens (`color-mix(in oklch, ...)` for derived tints); zero raw hex/rgb/hsl/oklch literals.
2. Use only `.it-*` classes listed in `DEFINED_IT_CLASSES` and canonical `It*` primitives / TS bridge helpers.
3. Use tokenized spacing, radii, typography, motion, and z-index variables (zero raw px/rem dimensions outside allowlists).
4. Use `idle-theme-icons::IconId` (or TS `createIconSvg`/`createItIcon`); never inline UI `<svg>` (charts require `data-it-chart="true"`).
5. Zero banned emoji or Unicode UI icon glyphs (`IT004`).
6. Single-Tooltip Rule (`IT005`): never emit native `title=`/`title:`/`.title =` or non-`<head>` `<title>`; use `ItTooltip`/`ItInfoTip`/`aria-label`, configured via `ItTooltipConfig` / `configureItTooltips` and bridged over native webviews via `registerItTooltipHost`.
7. Button Parity Rule (`IT006`): every button carries a canonical `.it-*` class; `.it-icon-btn` requires `aria-label`; light/dark theme toggles MUST use `ItThemeToggle` (or TS `createItThemeToggle`) with `IconId::Sun`/`IconId::Moon` (never text-only `"Light"`/`"Dark"` buttons).
8. 3-Plane Blur Budget (`IT008`): `backdrop-filter` is restricted to Plane 2 leaf selectors only.
9. Apply `.it-num` (tabular numerals) to prices, metrics, timers, and numeric table columns.
10. COEP-safe local/system fonts only (`IT010`), zero local path leaks, `#![forbid(unsafe_code)]`, UTF-8 LF-only (`IT011`), line caps (`IT012`).

## Density Tokens

| Density | Control H | Control Sm H | TopBar H | Sidebar W | Card Pad | Page Gap | Table Row H |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `comfortable` | `34px` | `28px` | `52px` | `256px` | `16px` | `16px` | `38px` |
| `compact` | `28px` | `24px` | `44px` | `224px` | `12px` | `12px` | `30px` |

## Built-In Themes (16, Programmatic WCAG 2.1 Ratios)

| ID | Name | Kind | `text_primary`/surface | `text_muted`/surface | Alias |
| :--- | :--- | :---: | :---: | :---: | :---: |
| `idle-midnight` | Idle Midnight | `dark` | `14.81` | `6.01` | `dark` |
| `obsidian-emerald` | Obsidian Emerald | `dark` | `16.72` | `6.47` | - |
| `midnight-cobalt` | Midnight Cobalt | `dark` | `16.35` | `6.51` | - |
| `aurora-rose` | Aurora Rose | `dark` | `16.64` | `6.17` | - |
| `kit-violet-dark` | Royal Violet | `dark` | `16.23` | `6.11` | - |
| `oled-stealth` | OLED Stealth | `dark` | `17.87` | `6.21` | - |
| `tokyo-night` | Tokyo Night | `dark` | `9.02` | `6.03` | - |
| `catppuccin-mocha` | Catppuccin Mocha | `dark` | `10.22` | `5.91` | - |
| `nord-frost` | Nord Frost | `dark` | `10.84` | `6.37` | - |
| `amber-terminal` | Amber Terminal | `dark` | `14.71` | `6.02` | - |
| `idle-daylight` | Idle Daylight | `light` | `17.74` | `6.39` | `light` |
| `frosted-quartz` | Frosted Quartz | `light` | `17.85` | `6.39` | - |
| `kit-violet-light` | Royal Violet Daylight | `light` | `17.74` | `6.24` | - |
| `catppuccin-latte` | Catppuccin Latte | `light` | `12.36` | `6.56` | - |
| `warm-paper` | Warm Paper | `light` | `15.42` | `6.81` | - |
| `nord-snow` | Nord Snow | `light` | `11.84` | `6.30` | - |

## Polarity-Aware Accent Swatches (11)

| ID | Name | Dark Hex | Light Hex |
| :--- | :--- | :---: | :---: |
| `electric-teal` | Electric Teal | `#2dd4bf` | `#0d5650` |
| `obsidian-emerald` | Emerald | `#34d399` | `#045d43` |
| `sapphire-ice` | Sapphire | `#6cb4ff` | `#1e40af` |
| `soft-lavender` | Soft Lavender | `#c4b5fd` | `#5b21b6` |
| `aurora-rose` | Aurora Rose | `#f98ca5` | `#9f1239` |
| `amber-gold` | Amber Gold | `#fbbf24` | `#78430b` |
| `cyan-pulse` | Cyan Pulse | `#38bdf8` | `#035388` |
| `coral-flame` | Coral Flame | `#fb923c` | `#92300f` |
| `orchid-violet` | Orchid | `#e879f9` | `#86198f` |
| `mint-frost` | Mint Frost | `#5eead4` | `#0d5550` |
| `lime-spark` | Lime Spark | `#a3e635` | `#365314` |

## Canonical Components (by Category)

- **Actions & Controls:** `ItButton`, `ItButtonGroup`, `ItIconButton`, `ItThemeToggle`, `ItSegmented`, `ItSwitch`, `ItCheckbox`, `ItRadioGroup`, `ItRadioCard`, `ItInput`, `ItSearchInput`, `ItTextarea`, `ItSelect`, `ItSlider`, `ItSlideToConfirm`, `ItColorPicker`, `ItField`, `ItSettingRow`, `ItHotkeyInput`, `ItSecretInput`
- **Agent & Workflows:** `ItTurnStatusBar`, `ItAgentMessage`, `ItPromptComposer`, `ItPhasePipeline`, `ItBlockingNotice`, `ItVideoClipPreview`, `ItRepoNavItem`, `ItDualAgentWorkspace`, `ItAgentPaneHeader`, `ItComposerTargetBar`, `ItAgentActivityStream`, `ItThinkingBlock`, `ItPlanChecklist`, `ItToolActivityRow`, `ItLiveHeartbeatStrip`, `ItAutoScrollPane`, `ItToolActivityGroup`, `ItAttachmentDropZone`, `ItAttachmentChip`, `ItDeliveryReceipt`
- **App Shell:** `ItAppShell`, `ItTopBar`, `ItSidebar`, `ItStatusFooter`, `ItContextualStrip`, `ItSplitPane`, `ItSettingsShell`, `ItPageHeader`, `ItToolbar`, `ItNavGroup`, `ItNavItem`, `ItNavLinkFrame`, `ItNavItemContent`, `ItSmartContextMenuGuard`
- **Containers:** `ItCard`, `ItKpiTile`, `ItDisclosure`, `ItTabBar`, `ItTile`, `ItTileHeader`, `ItFormGrid`, `ItExpandablePreview`
- **Data & Media:** `ItList`, `ItListRow`, `ItKeyValueStrip`, `ItBadge`, `ItStatusDot`, `ItProgressBar`, `ItChartFrame`, `ItMediaFrame`, `ItLogConsole`, `ItTable`, `ItSortHeader`, `ItTableEmptyRow`, `ItChartLegend`, `ItChartYAxis`, `ItLevelMeter`, `ItAvatar`, `ItChip`, `ItMarkdownView`, `ItStatusRow`
- **Feedback & Overlays:** `ItModal`, `ItDrawer`, `ItInfoTip`, `ItTooltip`, `ItPopover`, `ItOverlayBounds`, `ItToastStack`, `ItToast`, `ItBanner`, `ItEmptyState`, `ItSpinner`, `ItSkeleton`, `ItConfirmModal`, `ItInlineConfirm`, `ItContextMenu`, `ItContextMenuSection`, `ItContextMenuItem`, `ItContextMenuDivider`, `ItContextMenuControlRow`, `ItContextMenuSliderRow`
- **Provider & Icons:** `ItThemeProvider`, `ItDensityZone`, `ItIcon`
- **Settings:** `ItAppearanceSettingsPanel`

## Icons (102 SVG Variants across 37 Semantic Groups)

- **nav (24):** settings, sun, moon, panel-left, close, info, search, layout-grid, home, arrow-left, arrow-right, arrow-up, arrow-down, arrow-left-right, chevron-left, chevron-right, chevron-down, chevron-up, chevrons-up-down, more-horizontal, grip-vertical, clock, maximize, help-circle
- **actions (26):** refresh, play, pause, stop, plus, minus, pin, check, alert-triangle, alert-circle, x-circle, external-link, star, star-filled, copy, trash, save, folder-open, download, upload, loader, user-plus, paperclip, file, eye, eye-off
- **domain (39):** terminal, activity, thermometer, zap, shield-check, lock, key-round, send, mail, cpu, memory, gpu, network, hard-drive, list-tree, trending-up, tv, layers, mic, mic-off, headphones, headphones-off, volume, volume-mute, volume-low, phone, phone-call, phone-off, phone-incoming, phone-missed, git-branch, git-commit, video, folder-git, image, bell, bell-off, message-square, plug
- **lab (13):** flask, users, swords, crosshair, brain, trophy, dice, bar-chart, line-chart, scroll-text, repeat, sparkles, bot
- Group 33 (`status_presence_dot`): CSS `.it-dot`. Group 36 (`app_branding_tray`): app-owned brand assets.

## Optional Series Namespaces & Domain Extensions

| Namespace | Variables |
| :--- | :--- |
| `market` (`SeriesNamespace::Market`) | `--series-price`, `--series-vwap`, `--series-bull`, `--series-spy`, `--series-shadow`, `--series-volume`, `--series-bear`, `--series-signal` |
| `telemetry` (`SeriesNamespace::Telemetry`) | `--series-cpu`, `--series-ram`, `--series-gpu`, `--series-net-down`, `--series-net-up`, `--series-disk`, `--series-temp`, `--series-pinned` |

App-specific domain variables belong in each consuming repository's `.idle-theme-check.toml` allowlists.

## Guardrail Rules (`IT001`-`IT023`)

- `IT001`: `no-raw-colors` (fix: `manual`)
- `IT002`: `no-raw-dimensions` (fix: `unsafe`)
- `IT003`: `no-raw-inline-svg` (fix: `manual`)
- `IT004`: `no-banned-unicode-icons` (fix: `manual`)
- `IT005`: `single-tooltip` (fix: `manual`)
- `IT006`: `button-parity` (fix: `manual`)
- `IT007`: `approved-classes-and-vars` (fix: `manual`)
- `IT008`: `no-nested-backdrop-filter` (fix: `manual`)
- `IT009`: `no-legacy-unprefixed-vars` (fix: `safe`)
- `IT010`: `no-external-urls-or-local-paths` (fix: `manual`)
- `IT011`: `safety-and-hygiene` (fix: `safe`)
- `IT012`: `file-line-caps` (fix: `manual`)
- `IT013`: `no-stacked-legacy-btn-classes` (fix: `manual`)
- `IT014`: `no-app-local-overlay-reimplementation` (fix: `manual`)
- `IT015`: `no-unwrapped-select` (fix: `manual`)
- `IT016`: `no-legacy-data-theme-attrs` (fix: `safe`)
- `IT017`: `canonical-theme-toggle` (fix: `manual`)
- `IT018`: `no-focus-outline-suppression` (fix: `safe`)
- `IT019`: `logical-css-properties` (fix: `safe`)
- `IT020`: `interactive-keyboard-parity` (fix: `manual`)
- `IT021`: `focus-visible-shadow-guard` (fix: `unsafe`)
- `IT022`: `cargo-dependency-drift` (fix: `manual`)
- `IT023`: `prefer-canonical-component` (fix: `manual`)
- Tier 3 advisory rules `IT013`-`IT017`, `IT023` (`prefer-canonical-component`), and M3/WCAG/APG/HIG standards rules `IT018`-`IT021` default to `warn` for non-breaking consumer upgrades (enforced as `error` in `idle-theme`'s `.idle-theme-check.toml`), support `[rules]` overrides (`"off" | "warn" | "error"`), and support targeted single-line `idle-theme-allow: IT0XX` comments.
- `IT022` (`cargo-dependency-drift`) is opt-in via `[cargo_deps]` in `.idle-theme-check.toml` (inactive for unconfigured consumers; supports `edition`, `rust_version`, `resolver`, `require_workspace_inheritance`, `idle_theme_tag`, `pinned_versions`, `min_versions`, `check_lockfile = "off" | "warn" | "error"`, and `# idle-theme-allow: IT022`).

## Auto-Fix & AI JSON Report

- **JSON Report (`--format json`):** Schema v2 emits `counts_by_fix_safety`, per-violation `rule_slug`, `fix_safety` (`safe | unsafe | manual`), `suggested_replacement`, `rationale`, and optional `fix_summary`.
- **Safe `--fix`:** Lossless repairs only (`IT009` var refs, `IT011` BOM/LF, `IT016` `data-it-*` attrs, `IT018` focus outline, `IT019` logical CSS); add `--dry-run` to preview.
- **Gated `--unsafe-fixes`:** Opt-in heuristic repairs (`IT002` dimension token mapping, `IT021` `:not(:focus-visible)` selector guards). Always inspect with `--dry-run` first.
- **Wrappers & Fleet Audit:** `scripts/check-theme.ps1` / `scripts/check-theme.sh` delegate directly to `idle-theme-check` / `xtask`; `cargo xtask audit-consumers` runs read-only or `--fix` audits across consumer repos without Cargo builds; `cargo xtask audit-deps` reports cross-repo `Cargo.toml` drift and `Cargo.lock` duplicates/skew.

## Google M3 / WCAG 2.2 / WAI-ARIA APG / Apple HIG Standards (`IT018`-`IT021`)

- **Contrast & Targets:** WCAG 1.4.11 `>= 3.0:1` non-text borders (`--it-border-strong`) and dual-ring `--it-focus-ring` across all 16 themes; `>= 24x24px` desktop (`44px` on `pointer: coarse`); `--it-text-xs >= 0.75rem`.
- **Media & Polarity:** Unlayered `prefers-reduced-motion: reduce` (keeps `.it-spinner` rotating), `prefers-contrast: more`, `forced-colors: active` system keywords, static `color-scheme`, and `overscroll-behavior: contain` on scrollable overlays.
- **Keyboard & ARIA:** `IT018` bans stripping `:focus-visible` outlines; `IT019` enforces CSS logical properties for RTL; `IT020` bans positive `tabindex`, roleless `aria-disabled`, and mouse-only non-interactive handlers; `IT021` protects `:focus-visible` rings from `box-shadow` clobbering.

## Native Spellcheck & Context-Menu Host Contract

- Desktop WebView2 hosts MUST configure `with_disable_context_menu(false)` so native spellcheck suggestions (`Add to dictionary`, `Cut`/`Copy`/`Paste`) appear inside `ItTextarea` (`spellcheck: Some(true)` default) and `ItInput` (`spellcheck: Option<bool>`).
- `ItAppShell` mounts `ItSmartContextMenuGuard` by default to suppress browser chrome on non-editable UI while preserving native menus inside `textarea`, `input`, `[contenteditable="true"]`, active non-empty text selections, and `[data-it-context-menu]` surfaces.

## Reuse-First Policy (80-90% Rule, `IT023`)

- Before creating a new `It*` component or bespoke CSS class, hunt `ai/manifest.json` for an existing canonical primitive covering **80-90%** of the requirement. Prefer composing or extending an existing primitive via optional slots, variants, or props instead of duplicating it.

## Stop-and-Propose Protocol

If a required component, variant, token, or icon does not exist in `ai/manifest.json`, STOP before inventing bespoke CSS, raw colors, raw dimensions, inline SVGs, or emoji icons, and emit:

```markdown
[IDLE-THEME PROPOSAL]
- Consuming App & Screen: <app-id> — <repo-relative file path / route>
- Gap Type: <Component | Variant | Token | Icon | Domain Namespace Extension>
- Requested Name: <e.g., IconId::Filter / .it-stepper / --it-z-banner>
- Closest Existing Primitive: <existing It* / IconId / --it-* token and why it falls short>
- Scope Assessment: <Reusable across 2+ apps (add to idle-theme) | App-domain only (allowlist in idle-theme-check.toml)>
- Proposed Spec: <API/props, states, Comfortable vs Compact sizing, ARIA/keyboard, WCAG notes>
- Workaround Blocked: Confirm whether I should (A) add this to idle-theme & tag a release, (B) allowlist as app-domain in idle-theme-check.toml, or (C) reuse the closest existing primitive.
```
