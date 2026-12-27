//! Headless `dioxus-ssr` and logic tests for Wave S4 (Views 6, 7, and 7-view final sweep).

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_check::LintRuleId;
use idle_theme_core::{ThemeConfig, ThemeKind};
use idle_theme_css::DEFINED_IT_CLASSES;
use idle_theme_dioxus::{ItDualProfileState, ItProfileKind, ItThemeProvider};
use idle_theme_studio::views::contract_data::{
    ArtifactPreviewKind, ContractInspectorInit, ContractTab, RuleSeverityFilter,
    build_live_contract_snapshot,
};
use idle_theme_studio::views::contract_inspector::ContractInspectorPanel;
use idle_theme_studio::views::settings_preview::SettingsPreviewPanel;
use idle_theme_studio::views::settings_preview_meta::{
    SettingsPreviewInit, SettingsSyncMode, apply_profile_swap, apply_profile_switch,
};
use idle_theme_studio::{
    AppProfileId, DualProfileRecord, StudioBootContext, StudioPersistedState, StudioState,
    StudioView, StudioWorkbench, app::StudioWorkbenchProps, format_proposal_template,
};

fn render_view(view: StudioView, initial: StudioPersistedState) -> String {
    let boot = StudioBootContext {
        initial: StudioPersistedState {
            active_view: view,
            ..initial
        },
        state_path: None,
        persist_enabled: false,
        startup_notice: None,
    };
    let mut dom = VirtualDom::new_with_props(StudioWorkbench, StudioWorkbenchProps { boot });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[derive(Props, Clone, PartialEq)]
struct SettingsHarnessProps {
    init: SettingsPreviewInit,
}

#[component]
fn SettingsHarness(props: SettingsHarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    rsx! {
        ItThemeProvider {
            SettingsPreviewPanel { state, init: props.init }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct ContractHarnessProps {
    init: ContractInspectorInit,
}

#[component]
fn ContractHarness(props: ContractHarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    rsx! {
        ItThemeProvider {
            ContractInspectorPanel { state, init: props.init }
        }
    }
}

fn render_settings(init: SettingsPreviewInit) -> String {
    let mut dom = VirtualDom::new_with_props(SettingsHarness, SettingsHarnessProps { init });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn render_contract(init: ContractInspectorInit) -> String {
    let mut dom = VirtualDom::new_with_props(ContractHarness, ContractHarnessProps { init });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn strip_style_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(close_rel) = after.find("</style>") else {
            return out;
        };
        rest = &after[close_rel + "</style>".len()..];
    }
    out.push_str(rest);
    out
}

fn strip_textarea_contents(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<textarea") {
        out.push_str(&rest[..start]);
        let after_tag = &rest[start..];
        let Some(gt) = after_tag.find('>') else {
            out.push_str(after_tag);
            return out;
        };
        let open_tag = &after_tag[..=gt];
        if let Some(vp) = open_tag.find("value=\"") {
            out.push_str(&open_tag[..vp]);
            let vtail = &open_tag[vp + "value=\"".len()..];
            if let Some(ve) = vtail.find('"') {
                out.push_str("value=\"\"");
                out.push_str(&vtail[ve + 1..]);
            } else {
                out.push_str(vtail);
            }
        } else {
            out.push_str(open_tag);
        }
        let inner = &after_tag[gt + 1..];
        let Some(close_rel) = inner.find("</textarea>") else {
            return out;
        };
        rest = &inner[close_rel..];
    }
    out.push_str(rest);
    out
}

fn strip_color_input_values(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<input") {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(gt) = after.find('>') else {
            out.push_str(after);
            return out;
        };
        let tag = &after[..=gt];
        if tag.contains("type=\"color\"")
            && let Some(vp) = tag.find("value=\"")
        {
            out.push_str(&tag[..vp]);
            let vtail = &tag[vp + "value=\"".len()..];
            if let Some(ve) = vtail.find('"') {
                out.push_str("value=\"\"");
                out.push_str(&vtail[ve + 1..]);
            } else {
                out.push_str(vtail);
            }
        } else {
            out.push_str(tag);
        }
        rest = &after[gt + 1..];
    }
    out.push_str(rest);
    out
}

fn has_hex_color_literal(text: &str) -> bool {
    let bytes = text.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b != b'#' {
            continue;
        }
        let hex_len = bytes[idx + 1..]
            .iter()
            .take_while(|c| c.is_ascii_hexdigit())
            .count();
        let after_ok = idx + 1 + hex_len == bytes.len()
            || (!bytes[idx + 1 + hex_len].is_ascii_alphanumeric()
                && bytes[idx + 1 + hex_len] != b'-'
                && bytes[idx + 1 + hex_len] != b'_');
        if after_ok && matches!(hex_len, 3 | 4 | 6 | 8) {
            return true;
        }
    }
    false
}

fn has_inline_style_hex_or_px(html: &str) -> bool {
    let mut rest = html;
    while let Some(pos) = rest.find("style=\"") {
        let after = &rest[pos + "style=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        let val = &after[..end];
        if has_hex_color_literal(val) || val.to_ascii_lowercase().contains("px") {
            return true;
        }
        rest = &after[end + 1..];
    }
    false
}

fn has_external_url(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    for scheme in ["http://", "https://"] {
        let mut rest = lower.as_str();
        while let Some(pos) = rest.find(scheme) {
            let tail = &rest[pos..];
            if !tail.starts_with("http://www.w3.org/2000/svg")
                && !tail.starts_with("https://www.w3.org/2000/svg")
            {
                return true;
            }
            rest = &tail[scheme.len()..];
        }
    }
    false
}

fn extract_it_classes(html: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = html;
    while let Some(pos) = rest.find("class=\"") {
        let after = &rest[pos + "class=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        for tok in after[..end].split_whitespace() {
            if tok.starts_with("it-") {
                out.insert(tok.to_string());
            }
        }
        rest = &after[end + 1..];
    }
    out
}

fn assert_html_contract(label: &str, html: &str, forbid_raw_hex: bool) {
    let body = strip_style_blocks(html);
    assert!(!body.contains("title="), "{label}: native title= found");
    assert!(!body.contains("<title"), "{label}: native <title> found");
    assert!(!has_external_url(html), "{label}: external URL found");
    assert!(
        !has_inline_style_hex_or_px(&body),
        "{label}: raw #hex or px in inline style found"
    );
    if forbid_raw_hex {
        let cleaned = strip_color_input_values(&body);
        assert!(
            !has_hex_color_literal(&cleaned),
            "{label}: raw #hex found outside <style> and color input"
        );
    }
    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    for cls in extract_it_classes(&body) {
        assert!(
            defined.contains(cls.as_str()),
            "{label}: unregistered class '.{cls}'"
        );
    }
}

fn assert_market_dual_profile_lockout(market_body: &str) {
    assert!(
        market_body.contains("In use by KIT (31d)"),
        "idle-market missing sibling lockout badge"
    );
    let kit_tag = market_body
        .split("<button")
        .skip(1)
        .filter_map(|seg| seg.split('>').next())
        .find(|tag| tag.contains("data-it-card-theme=\"kit-violet-dark\""))
        .expect("kit-violet-dark card button rendered");
    assert!(
        kit_tag.contains("disabled=\"true\"")
            || kit_tag.contains(" disabled ")
            || kit_tag.contains(" disabled>"),
        "kit card should be disabled: {kit_tag}"
    );
    assert!(
        kit_tag.contains("aria-disabled=\"true\""),
        "kit card missing aria-disabled"
    );
    let std_tag = market_body
        .split("<button")
        .skip(1)
        .filter_map(|seg| seg.split('>').next())
        .find(|tag| tag.contains("data-it-card-theme=\"idle-midnight\""))
        .expect("idle-midnight card button rendered");
    assert!(std_tag.contains("aria-pressed=\"true\""));
    assert!(
        !std_tag.contains("disabled=\"true\"")
            && !std_tag.contains(" disabled ")
            && !std_tag.contains(" disabled>"),
        "active card must stay enabled: {std_tag}"
    );
}

#[test]
fn view6_settings_preview_renders_all_four_profiles_and_sync_modes() {
    let market_html = render_view(
        StudioView::SettingsPreview,
        StudioPersistedState {
            simulated_app: AppProfileId::IdleMarket,
            config: ThemeConfig::default_for(AppProfileId::IdleMarket.defaults()),
            ..StudioPersistedState::default()
        },
    );
    let market_body = strip_style_blocks(&market_html);
    for marker in [
        "it-settings-panel",
        "Theme Profiles",
        "Standard",
        "KIT (31d)",
        "Swap Themes",
        "KIT Violet (31d Compliance)",
        "KIT Violet Daylight (31d)",
        "Liquid (App default)",
        "Comfortable (App default)",
        "Price",
        "VWAP",
        "--series-price",
        "Sync with Studio Shell",
        "Isolated Sandbox",
        "Simulate OS Dark Mode",
        "Reset Simulated Profile",
    ] {
        assert!(
            market_body.contains(marker),
            "idle-market missing '{marker}'"
        );
    }
    assert_market_dual_profile_lockout(&market_body);
    assert_html_contract("view6-market", &market_html, true);

    let resource_html = render_view(
        StudioView::SettingsPreview,
        StudioPersistedState {
            simulated_app: AppProfileId::IdleResource,
            config: ThemeConfig::default_for(AppProfileId::IdleResource.defaults()),
            ..StudioPersistedState::default()
        },
    );
    let resource_body = strip_style_blocks(&resource_html);
    for marker in [
        "Crisp (App default)",
        "Comfortable (App default)",
        "CPU",
        "RAM",
        "GPU",
        "Net Down",
        "--series-cpu",
        "ResolvedTheme::effective_palette()",
    ] {
        assert!(
            resource_body.contains(marker),
            "idle-resource missing '{marker}'"
        );
    }
    assert!(!resource_body.contains("Theme Profiles"));
    assert_html_contract("view6-resource", &resource_html, true);

    let sync_html = render_view(
        StudioView::SettingsPreview,
        StudioPersistedState {
            simulated_app: AppProfileId::IdleSync,
            config: ThemeConfig::default_for(AppProfileId::IdleSync.defaults()),
            ..StudioPersistedState::default()
        },
    );
    let sync_body = strip_style_blocks(&sync_html);
    for marker in [
        "Crisp (App default)",
        "Compact",
        "0px blur",
        "Tauri 2 + Vanilla TypeScript bridge",
        "lime-spark",
    ] {
        assert!(sync_body.contains(marker), "idle-sync missing '{marker}'");
    }
    assert!(!sync_body.contains("Theme Profiles"));
    assert_html_contract("view6-sync", &sync_html, true);

    let sim_html = render_settings(SettingsPreviewInit {
        profile: Some(AppProfileId::IdleSimCraft),
        sync_mode: SettingsSyncMode::IsolatedSandbox,
        os_prefers_dark: Some(false),
    });
    let sim_body = strip_style_blocks(&sim_html);
    for marker in [
        "Isolated Sandbox active",
        "cyan-pulse",
        "data-it-swatch=\"cyan-pulse\"",
        "idle-midnight",
        "idle-daylight",
        "--status-cliff",
        "domain_nikke.css",
    ] {
        assert!(
            sim_body.contains(marker),
            "idle-sim-craft missing '{marker}'"
        );
    }
    assert!(!sim_body.contains("Theme Profiles"));
    assert_html_contract("view6-sim-craft-sandbox", &sim_html, true);

    let mut cfg = ThemeConfig::default_for(AppProfileId::IdleMarket.defaults());
    let mut dual = DualProfileRecord {
        active_kit: false,
        standard_theme_id: "idle-midnight".to_string(),
        kit_theme_id: "idle-midnight".to_string(),
        ..DualProfileRecord::default()
    };
    apply_profile_switch(&mut cfg, &mut dual, ItProfileKind::Kit31d, ThemeKind::Dark);
    assert!(dual.active_kit);
    assert_ne!(dual.standard_theme_id, dual.kit_theme_id);
    assert_eq!(cfg.active_dark_theme_id, dual.kit_theme_id);

    let prev_std = dual.standard_theme_id.clone();
    let prev_kit = dual.kit_theme_id.clone();
    let swapped = ItDualProfileState {
        active_profile: ItProfileKind::Kit31d,
        standard_theme_id: prev_kit.clone(),
        kit_theme_id: prev_std.clone(),
        ..ItDualProfileState::default()
    };
    apply_profile_swap(&mut cfg, &mut dual, swapped, ThemeKind::Dark);
    assert_eq!(dual.standard_theme_id, prev_kit);
    assert_eq!(dual.kit_theme_id, prev_std);
    assert_eq!(cfg.active_dark_theme_id, prev_std);
}

#[test]
fn view7_contract_inspector_renders_live_kpis_rules_allowlists_proposal_and_digests() {
    let html = render_view(
        StudioView::ContractInspector,
        StudioPersistedState::default(),
    );
    let body = strip_style_blocks(&html);
    for kpi in ["16", "11", "71 / 36", "167", "252", "12", "WCAG 16x11 PASS"] {
        assert!(body.contains(kpi), "view7 missing KPI '{kpi}'");
    }
    for rule in LintRuleId::ALL {
        assert!(body.contains(rule.as_str()), "missing rule {rule}");
        assert!(body.contains(rule.slug()), "missing slug {}", rule.slug());
    }
    for marker in [
        "idle-market",
        "idle-resource",
        "idle-sync",
        "idle-sim-craft",
        "--series-price",
        "--series-cpu",
        "--is-chrome-height",
        "ts/icons.ts",
        "domain_nikke.css",
        "--status-cliff",
        "[IDLE-THEME PROPOSAL]",
        "Copy Proposal Template",
        "Copy SHA-256 Manifest",
    ] {
        assert!(body.contains(marker), "view7 missing '{marker}'");
    }

    let snapshot = build_live_contract_snapshot();
    assert_eq!(snapshot.artifacts.len(), 10);
    for entry in &snapshot.artifacts {
        assert_eq!(entry.sha256.len(), 64);
        assert!(entry.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(
            body.contains(&entry.path),
            "missing artifact '{}'",
            entry.path
        );
        assert!(
            body.contains(&entry.sha256),
            "missing sha256 for '{}'",
            entry.path
        );
    }
    assert_html_contract("view7-default", &html, true);
}

#[test]
fn view7_contract_inspector_filters_determinism_and_raw_previews() {
    let snap1 = build_live_contract_snapshot();
    let snap2 = build_live_contract_snapshot();
    assert_eq!(snap1.artifacts, snap2.artifacts);
    assert!(snap1.wcag.failures.is_empty());

    let proposal = format_proposal_template("idle-market");
    assert!(proposal.contains("[IDLE-THEME PROPOSAL]"));
    assert!(
        snap1
            .contract_md
            .contains("- Workaround Blocked: Confirm whether I should (A) add this to idle-theme")
    );

    let filtered = render_contract(ContractInspectorInit {
        active_tab: ContractTab::Rules,
        rule_query: "backdrop".to_string(),
        ..ContractInspectorInit::default()
    });
    let fbody = strip_style_blocks(&filtered);
    assert!(fbody.contains("IT008"));
    assert!(fbody.contains("1 / 12 rules"));
    assert!(!fbody.contains("IT001\n"));
    assert_html_contract("view7-rule-search", &filtered, true);

    let warn_only = render_contract(ContractInspectorInit {
        active_tab: ContractTab::Rules,
        severity_filter: RuleSeverityFilter::Warn,
        ..ContractInspectorInit::default()
    });
    let wbody = strip_style_blocks(&warn_only);
    assert!(wbody.contains("IT009"));
    assert!(wbody.contains("1 / 12 rules"));

    let empty = render_contract(ContractInspectorInit {
        active_tab: ContractTab::Rules,
        rule_query: "zzznomatch".to_string(),
        ..ContractInspectorInit::default()
    });
    assert!(empty.contains("it-empty"));
    assert!(empty.contains("No guardrail rules match"));

    let sim_only = render_contract(ContractInspectorInit {
        active_tab: ContractTab::Allowlists,
        allowlist_app: Some(AppProfileId::IdleSimCraft),
        ..ContractInspectorInit::default()
    });
    let sbody = strip_style_blocks(&sim_only);
    assert!(sbody.contains("--status-cliff"));
    assert!(sbody.contains("domain_nikke.css (20 vars)"));
    assert!(!sbody.contains("--series-price"));
    assert_html_contract("view7-allowlist-sim", &sim_only, true);

    let md_preview = render_contract(ContractInspectorInit {
        active_tab: ContractTab::Artifacts,
        artifact_preview: ArtifactPreviewKind::ContractMd,
        ..ContractInspectorInit::default()
    });
    assert!(md_preview.contains("# idle-theme AI UI Contract"));
    assert!(md_preview.contains("Copy Full AI_UI_CONTRACT.md"));
    // AI_UI_CONTRACT.md documents rule IT005 ("title=") inside the read-only textarea value.
    assert_html_contract(
        "view7-preview-md",
        &strip_textarea_contents(&md_preview),
        true,
    );

    let json_preview = render_contract(ContractInspectorInit {
        active_tab: ContractTab::Artifacts,
        artifact_preview: ArtifactPreviewKind::ManifestJson,
        ..ContractInspectorInit::default()
    });
    assert!(json_preview.contains("urn:idle-theme:schema:manifest-v1"));
    assert!(json_preview.contains("accent_swatches"));
    assert!(
        snap1
            .manifest_json
            .contains("\"schema_version\": \"1.0.0\"")
    );
    assert!(json_preview.contains("Copy Full manifest.json"));
    assert_html_contract(
        "view7-preview-json",
        &strip_textarea_contents(&json_preview),
        true,
    );
}

#[test]
fn final_seven_view_contract_audit_zero_placeholders() {
    for view in StudioView::ALL {
        let html = render_view(view, StudioPersistedState::default());
        let body = strip_style_blocks(&html);
        for banned in [
            "PlaceholderView",
            "Wave S1 shell",
            "studio-placeholder-grid",
            "Full view controls ship in",
        ] {
            assert!(
                !html.contains(banned),
                "stale placeholder text '{banned}' on {view:?}"
            );
        }
        assert!(body.contains("aria-current=\"page\""), "missing active nav");
        let forbid_raw_hex = !matches!(view, StudioView::OverviewTokens | StudioView::ThemeEditor);
        assert_html_contract(&format!("final-{view:?}"), &html, forbid_raw_hex);
    }
}
