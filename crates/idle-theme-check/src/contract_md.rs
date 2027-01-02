//! Markdown renderer for `ai/AI_UI_CONTRACT.md` (strictly `<= 250` lines).

use core::fmt::Write as _;
use std::collections::BTreeMap;

use idle_theme_core::{BUILTIN_SWATCHES, BUILTIN_THEMES, WcagReport, round2};
use idle_theme_css::{DEFINED_IT_CLASSES, DEFINED_IT_VARS};
use idle_theme_icons::{ALL_ICONS, IconCategory, IconGroup};

use crate::component_meta::ComponentSpec;
use crate::model::LintRuleId;

const TOP_10_RULES: &[&str] = &[
    "Use only `--it-*` CSS tokens (`color-mix(in oklch, ...)` for derived tints); zero raw hex/rgb/hsl/oklch literals.",
    "Use only `.it-*` classes listed in `DEFINED_IT_CLASSES` and canonical `It*` primitives / TS bridge helpers.",
    "Use tokenized spacing, radii, typography, motion, and z-index variables (zero raw px/rem dimensions outside allowlists).",
    "Use `idle-theme-icons::IconId` (or TS `createIconSvg`/`createItIcon`); never inline UI `<svg>` (charts require `data-it-chart=\"true\"`).",
    "Zero banned emoji or Unicode UI icon glyphs (`IT004`).",
    "Single-Tooltip Rule (`IT005`): never emit native `title=`/`title:`/`.title =` or non-`<head>` `<title>`; use `ItTooltip`/`ItInfoTip`/`aria-label`, configured via `ItTooltipConfig` / `configureItTooltips` and bridged over native webviews via `registerItTooltipHost`.",
    "Button Parity Rule (`IT006`): every button carries a canonical `.it-*` class; `.it-icon-btn` requires `aria-label`; light/dark theme toggles MUST use `ItThemeToggle` (or TS `createItThemeToggle`) with `IconId::Sun`/`IconId::Moon` (never text-only `\"Light\"`/`\"Dark\"` buttons).",
    "3-Plane Blur Budget (`IT008`): `backdrop-filter` is restricted to Plane 2 leaf selectors only.",
    "Apply `.it-num` (tabular numerals) to prices, metrics, timers, and numeric table columns.",
    "COEP-safe local/system fonts only (`IT010`), zero local path leaks, `#![forbid(unsafe_code)]`, UTF-8 LF-only (`IT011`), line caps (`IT012`).",
];

/// Renders the deterministic, concise `ai/AI_UI_CONTRACT.md` document.
#[must_use]
pub(crate) fn build_contract_markdown(
    components: &[ComponentSpec],
    wcag_reports: &[WcagReport],
) -> String {
    let mut out = String::with_capacity(8192);
    let _ = writeln!(out, "# idle-theme AI UI Contract\n");
    let _ = writeln!(
        out,
        "- Version: `{}` | MSRV: `1.95` | Edition: `2024` | Generator: `idle-theme-check export-contract`",
        env!("CARGO_PKG_VERSION")
    );
    let _ = writeln!(
        out,
        "- Machine catalog: `ai/manifest.json` (`{}` themes, `{}` swatches, `{}` icons / `{}` groups, `{}` vars, `{}` classes).",
        BUILTIN_THEMES.len(),
        BUILTIN_SWATCHES.len(),
        ALL_ICONS.len(),
        IconGroup::ALL.len(),
        DEFINED_IT_VARS.len(),
        DEFINED_IT_CLASSES.len()
    );
    out.push_str("\n## Top 10 Non-Negotiable UI Rules\n\n");
    for (idx, rule) in TOP_10_RULES.iter().enumerate() {
        let _ = writeln!(out, "{}. {rule}", idx + 1);
    }

    out.push_str("\n## Density Tokens\n\n");
    out.push_str(
        "| Density | Control H | Control Sm H | TopBar H | Sidebar W | Card Pad | Page Gap | Table Row H |\n",
    );
    out.push_str("| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |\n");
    out.push_str(
        "| `comfortable` | `34px` | `28px` | `52px` | `256px` | `16px` | `16px` | `38px` |\n",
    );
    out.push_str("| `compact` | `28px` | `24px` | `44px` | `224px` | `12px` | `12px` | `30px` |\n");

    out.push_str("\n## Built-In Themes (16, Programmatic WCAG 2.1 Ratios)\n\n");
    out.push_str("| ID | Name | Kind | `text_primary`/surface | `text_muted`/surface | Alias |\n");
    out.push_str("| :--- | :--- | :---: | :---: | :---: | :---: |\n");
    for (t, r) in BUILTIN_THEMES.iter().zip(wcag_reports.iter()) {
        let alias = match t.id.as_str() {
            "idle-midnight" => "`dark`",
            "idle-daylight" => "`light`",
            _ => "-",
        };
        let _ = writeln!(
            out,
            "| `{}` | {} | `{}` | `{:.2}` | `{:.2}` | {} |",
            t.id.as_str(),
            t.name.as_ref(),
            t.kind.as_str(),
            round2(r.text_primary_on_surface.ratio),
            round2(r.text_muted_on_surface.ratio),
            alias
        );
    }

    out.push_str("\n## Polarity-Aware Accent Swatches (11)\n\n");
    out.push_str("| ID | Name | Dark Hex | Light Hex |\n| :--- | :--- | :---: | :---: |\n");
    for s in &BUILTIN_SWATCHES {
        let _ = writeln!(
            out,
            "| `{}` | {} | `{}` | `{}` |",
            s.id.as_str(),
            s.name,
            s.dark_hex,
            s.light_hex
        );
    }

    out.push_str("\n## Canonical Components (by Category)\n\n");
    let mut by_cat: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for c in components {
        by_cat.entry(c.category).or_default().push(c.id);
    }
    for (cat, ids) in by_cat {
        let _ = write!(out, "- **{cat}:** ");
        for (idx, id) in ids.iter().enumerate() {
            if idx > 0 {
                out.push_str(", ");
            }
            out.push('`');
            out.push_str(id);
            out.push('`');
        }
        out.push('\n');
    }

    let _ = writeln!(
        out,
        "\n## Icons ({} SVG Variants across {} Semantic Groups)\n",
        ALL_ICONS.len(),
        IconGroup::ALL.len()
    );
    for cat in IconCategory::ALL {
        let count = ALL_ICONS.iter().filter(|s| s.category == cat).count();
        let _ = write!(out, "- **{} ({count}):** ", cat.as_str());
        let mut first = true;
        for s in ALL_ICONS.iter().filter(|s| s.category == cat) {
            if !first {
                out.push_str(", ");
            }
            first = false;
            out.push_str(s.slug);
        }
        out.push('\n');
    }
    out.push_str("- Group 33 (`status_presence_dot`): CSS `.it-dot`. Group 36 (`app_branding_tray`): app-owned brand assets.\n");

    out.push_str("\n## Optional Series Namespaces & Domain Extensions\n\n| Namespace | Variables |\n| :--- | :--- |\n");
    out.push_str("| `market` (`SeriesNamespace::Market`) | `--series-price`, `--series-vwap`, `--series-bull`, `--series-spy`, `--series-shadow`, `--series-volume`, `--series-bear`, `--series-signal` |\n");
    out.push_str("| `telemetry` (`SeriesNamespace::Telemetry`) | `--series-cpu`, `--series-ram`, `--series-gpu`, `--series-net-down`, `--series-net-up`, `--series-disk`, `--series-temp`, `--series-pinned` |\n");
    out.push_str("\nApp-specific domain variables belong in each consuming repository's `.idle-theme-check.toml` allowlists.\n");

    out.push_str("\n## Guardrail Rules (`IT001`-`IT023`)\n\n");
    for rule in LintRuleId::ALL {
        let meta = crate::advice::rule_metadata(rule);
        let _ = writeln!(
            out,
            "- `{}`: `{}` (fix: `{}`)",
            rule.as_str(),
            rule.slug(),
            meta.fix_safety.as_str()
        );
    }
    out.push_str("- Tier 3 advisory rules `IT013`-`IT017`, `IT023` (`prefer-canonical-component`), and M3/WCAG/APG/HIG standards rules `IT018`-`IT021` default to `warn` for non-breaking consumer upgrades (enforced as `error` in `idle-theme`'s `.idle-theme-check.toml`), support `[rules]` overrides (`\"off\" | \"warn\" | \"error\"`), and support targeted single-line `idle-theme-allow: IT0XX` comments.\n");
    out.push_str("- `IT022` (`cargo-dependency-drift`) is opt-in via `[cargo_deps]` in `.idle-theme-check.toml` (inactive for unconfigured consumers; supports `edition`, `rust_version`, `resolver`, `require_workspace_inheritance`, `idle_theme_tag`, `pinned_versions`, `min_versions`, `check_lockfile = \"off\" | \"warn\" | \"error\"`, and `# idle-theme-allow: IT022`).\n");
    out.push_str("\n## Auto-Fix & AI JSON Report\n\n");
    out.push_str("- **JSON Report (`--format json`):** Schema v2 emits `counts_by_fix_safety`, per-violation `rule_slug`, `fix_safety` (`safe | unsafe | manual`), `suggested_replacement`, `rationale`, and optional `fix_summary`.\n");
    out.push_str("- **Safe `--fix`:** Lossless repairs only (`IT009` var refs, `IT011` BOM/LF, `IT016` `data-it-*` attrs, `IT018` focus outline, `IT019` logical CSS); add `--dry-run` to preview.\n");
    out.push_str("- **Gated `--unsafe-fixes`:** Opt-in heuristic repairs (`IT002` dimension token mapping, `IT021` `:not(:focus-visible)` selector guards). Always inspect with `--dry-run` first.\n");
    out.push_str("- **Wrappers & Fleet Audit:** `scripts/check-theme.ps1` / `scripts/check-theme.sh` delegate directly to `idle-theme-check` / `xtask`; `cargo xtask audit-consumers` runs read-only or `--fix` audits across consumer repos without Cargo builds; `cargo xtask audit-deps` reports cross-repo `Cargo.toml` drift and `Cargo.lock` duplicates/skew.\n");
    out.push_str(
        "\n## Google M3 / WCAG 2.2 / WAI-ARIA APG / Apple HIG Standards (`IT018`-`IT021`)\n\n",
    );
    out.push_str("- **Contrast & Targets:** WCAG 1.4.11 `>= 3.0:1` non-text borders (`--it-border-strong`) and dual-ring `--it-focus-ring` across all 16 themes; `>= 24x24px` desktop (`44px` on `pointer: coarse`); `--it-text-xs >= 0.75rem`.\n");
    out.push_str("- **Media & Polarity:** Unlayered `prefers-reduced-motion: reduce` (keeps `.it-spinner` rotating), `prefers-contrast: more`, `forced-colors: active` system keywords, static `color-scheme`, and `overscroll-behavior: contain` on scrollable overlays.\n");
    out.push_str("- **Keyboard & ARIA:** `IT018` bans stripping `:focus-visible` outlines; `IT019` enforces CSS logical properties for RTL; `IT020` bans positive `tabindex`, roleless `aria-disabled`, and mouse-only non-interactive handlers; `IT021` protects `:focus-visible` rings from `box-shadow` clobbering.\n");

    out.push_str("\n## Native Spellcheck & Context-Menu Host Contract\n\n");
    out.push_str("- Desktop WebView2 hosts MUST configure `with_disable_context_menu(false)` so native spellcheck suggestions (`Add to dictionary`, `Cut`/`Copy`/`Paste`) appear inside `ItTextarea` (`spellcheck: Some(true)` default) and `ItInput` (`spellcheck: Option<bool>`).\n");
    out.push_str("- `ItAppShell` mounts `ItSmartContextMenuGuard` by default to suppress browser chrome on non-editable UI while preserving native menus inside `textarea`, `input`, `[contenteditable=\"true\"]`, active non-empty text selections, and `[data-it-context-menu]` surfaces.\n");

    out.push_str("\n## Reuse-First Policy (80-90% Rule, `IT023`)\n\n");
    out.push_str("- Before creating a new `It*` component or bespoke CSS class, hunt `ai/manifest.json` for an existing canonical primitive covering **80-90%** of the requirement. Prefer composing or extending an existing primitive via optional slots, variants, or props instead of duplicating it.\n");
    out.push_str("\n## Stop-and-Propose Protocol\n\n");
    out.push_str("If a required component, variant, token, or icon does not exist in `ai/manifest.json`, STOP before inventing bespoke CSS, raw colors, raw dimensions, inline SVGs, or emoji icons, and emit:\n\n");
    out.push_str("```markdown\n[IDLE-THEME PROPOSAL]\n");
    out.push_str("- Consuming App & Screen: <app-id> — <repo-relative file path / route>\n");
    out.push_str("- Gap Type: <Component | Variant | Token | Icon | Domain Namespace Extension>\n");
    out.push_str("- Requested Name: <e.g., IconId::Filter / .it-stepper / --it-z-banner>\n");
    out.push_str("- Closest Existing Primitive: <existing It* / IconId / --it-* token and why it falls short>\n");
    out.push_str("- Scope Assessment: <Reusable across 2+ apps (add to idle-theme) | App-domain only (allowlist in idle-theme-check.toml)>\n");
    out.push_str("- Proposed Spec: <API/props, states, Comfortable vs Compact sizing, ARIA/keyboard, WCAG notes>\n");
    out.push_str("- Workaround Blocked: Confirm whether I should (A) add this to idle-theme & tag a release, (B) allowlist as app-domain in idle-theme-check.toml, or (C) reuse the closest existing primitive.\n```\n");
    out
}
