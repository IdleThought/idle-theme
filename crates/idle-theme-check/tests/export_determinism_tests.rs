//! Determinism, SHA-256, manifest schema, contract, and TS bridge tests.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use idle_theme_check::{
    DeterminismStatus, LegacyStage, LintConfig, canonicalize_json_value, export_contract,
    export_ts_bridge, render_contract_files, render_ts_files, run_lint, sha256_hex,
    verify_all_builtin_wcag, verify_determinism,
};
use idle_theme_css::DEFINED_IT_CLASSES;
use idle_theme_icons::ALL_ICONS;
use serde_json::Value;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from("../.."))
}

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-export-test-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp export dir");
    dir
}

#[test]
fn sha256_matches_nist_fips_180_4_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn double_run_exports_are_byte_for_byte_identical() {
    let ai_a = temp_dir("ai-a");
    let ai_b = temp_dir("ai-b");
    let ts_a = temp_dir("ts-a");
    let ts_b = temp_dir("ts-b");

    let ea = export_contract(&ai_a, false).expect("export ai a");
    let eb = export_contract(&ai_b, false).expect("export ai b");
    assert_eq!(ea, eb);

    let ta = export_ts_bridge(&ts_a, false, false).expect("export ts a");
    let tb = export_ts_bridge(&ts_b, false, false).expect("export ts b");
    assert_eq!(ta, tb);

    let det = verify_determinism(&ai_a, &ts_a).expect("verify determinism");
    assert!(det.ok);
    assert_eq!(det.entries.len(), 11);
    assert!(
        det.entries
            .iter()
            .all(|e| e.status == DeterminismStatus::Match)
    );

    let root = workspace_root();
    let disk_det =
        verify_determinism(&root.join("ai"), &root.join("ts")).expect("verify on-disk ai/ts");
    assert!(
        disk_det.ok,
        "on-disk ai/ or ts/ drifted: {:?}",
        disk_det.entries
    );

    let _ = fs::remove_dir_all(&ai_a);
    let _ = fs::remove_dir_all(&ai_b);
    let _ = fs::remove_dir_all(&ts_a);
    let _ = fs::remove_dir_all(&ts_b);
}

#[test]
fn manifest_json_and_ai_contract_match_canonical_specs() {
    let files = render_contract_files().expect("render contract files");
    let manifest_raw = files.get("manifest.json").expect("manifest.json");
    let contract_md = files.get("AI_UI_CONTRACT.md").expect("AI_UI_CONTRACT.md");

    let contract_lines = contract_md.lines().count();
    assert!(
        contract_lines <= 250,
        "AI_UI_CONTRACT.md exceeds 250 lines ({contract_lines})"
    );
    assert!(contract_md.contains("[IDLE-THEME PROPOSAL]"));
    assert!(contract_md.contains("Stop-and-Propose Protocol"));
    assert!(contract_md.contains("Workaround Blocked"));
    assert!(contract_md.contains("ItThemeToggle"));
    assert!(contract_md.contains("createItThemeToggle"));
    assert!(contract_md.contains("with_disable_context_menu(false)"));
    assert!(contract_md.contains("ItSmartContextMenuGuard"));
    assert!(contract_md.contains("- **Agent & Workflows:**"));
    assert!(!contract_md.contains("- **Orchestration:**"));
    assert!(!contract_md.contains("Wave 2"));
    assert!(contract_md.contains("14.81"));
    assert!(contract_md.contains("Reuse-First Policy"));
    assert!(contract_md.contains("80-90%"));
    for code in [
        "IT013",
        "IT014",
        "IT015",
        "IT016",
        "IT017",
        "IT023",
        "idle-theme-allow",
    ] {
        assert!(
            contract_md.contains(code),
            "AI_UI_CONTRACT.md missing {code}"
        );
    }

    let manifest: Value = serde_json::from_str(manifest_raw).expect("valid manifest JSON");
    assert_eq!(manifest["themes"].as_array().map(Vec::len), Some(16));
    assert_eq!(
        manifest["accent_swatches"].as_array().map(Vec::len),
        Some(11)
    );
    assert_eq!(manifest["icons"].as_array().map(Vec::len), Some(102));
    assert_eq!(manifest["icon_groups"].as_array().map(Vec::len), Some(37));

    let midnight = manifest["themes"]
        .as_array()
        .expect("themes array")
        .iter()
        .find(|t| t["id"] == "idle-midnight")
        .expect("idle-midnight present");
    assert_eq!(midnight["wcag_text_primary_on_surface"], 14.81);
    assert_eq!(midnight["wcag_text_muted_on_surface"], 6.01);

    let ns_obj = manifest["allowlisted_domain_namespaces"]
        .as_object()
        .expect("allowlisted_domain_namespaces object");
    assert!(
        ns_obj["market"]
            .as_array()
            .expect("market array")
            .iter()
            .any(|v| v == "--series-price"),
        "--series-price must be listed under market"
    );
    assert!(
        ns_obj["telemetry"]
            .as_array()
            .expect("telemetry array")
            .iter()
            .any(|v| v == "--series-cpu"),
        "--series-cpu must be listed under telemetry"
    );
    for app_name in [
        "idle-market",
        "idle-resource",
        "idle-sync",
        "idle-sim-craft",
        "idle-orchestration",
    ] {
        assert!(
            !ns_obj.contains_key(app_name),
            "allowlisted_domain_namespaces must not hardcode consumer app '{app_name}'"
        );
    }
    let lint_rules = manifest["lint_rules"].as_array().expect("lint_rules array");
    assert_eq!(lint_rules.len(), 23);
    assert!(lint_rules.iter().any(|v| v == "IT013"));
    assert!(lint_rules.iter().any(|v| v == "IT017"));
    assert!(lint_rules.iter().any(|v| v == "IT018"));
    assert!(lint_rules.iter().any(|v| v == "IT021"));
    assert!(lint_rules.iter().any(|v| v == "IT022"));
    assert!(lint_rules.iter().any(|v| v == "IT023"));

    let catalog = manifest["lint_rule_catalog"]
        .as_array()
        .expect("lint_rule_catalog array");
    assert_eq!(catalog.len(), 23);
    assert!(
        catalog
            .iter()
            .all(|e| matches!(e["fix_safety"].as_str(), Some("safe" | "unsafe" | "manual")))
    );
    assert_eq!(manifest["cli_contract"]["report_schema_version"], 2);
    assert_eq!(
        manifest["cli_contract"]["safe_fix_rules"]
            .as_array()
            .map(Vec::len),
        Some(5)
    );
    assert_eq!(
        manifest["cli_contract"]["unsafe_fix_rules"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );
    assert!(contract_md.contains("--unsafe-fixes"));

    let components = manifest["components"].as_array().expect("components array");
    assert_component_categories_and_classes(contract_md, components);

    let wcag_summary = verify_all_builtin_wcag();
    assert_eq!(wcag_summary.themes_checked, 16);
    assert_eq!(wcag_summary.swatches_checked, 11);
    assert!(
        wcag_summary.failures.is_empty(),
        "WCAG failures: {:?}",
        wcag_summary.failures
    );
}

fn assert_component_categories_and_classes(contract_md: &str, components: &[Value]) {
    let defined_classes: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    assert!(
        components.iter().any(|c| c["id"] == "ItThemeToggle"),
        "manifest.json missing ItThemeToggle component"
    );
    for id in [
        "ItNavGroup",
        "ItNavItem",
        "ItListRow",
        "ItToastStack",
        "ItLevelMeter",
        "ItAvatar",
        "ItChip",
        "ItHotkeyInput",
        "ItContextMenu",
        "ItContextMenuItem",
        "ItContextMenuSliderRow",
        "ItOverlayBounds",
        "ItTurnStatusBar",
        "ItAgentMessage",
        "ItPromptComposer",
        "ItPhasePipeline",
        "ItBlockingNotice",
        "ItVideoClipPreview",
        "ItRepoNavItem",
        "ItDualAgentWorkspace",
        "ItAgentPaneHeader",
        "ItComposerTargetBar",
        "ItAgentActivityStream",
        "ItThinkingBlock",
        "ItPlanChecklist",
        "ItToolActivityRow",
        "ItLiveHeartbeatStrip",
        "ItAutoScrollPane",
        "ItToolActivityGroup",
        "ItMarkdownView",
        "ItExpandablePreview",
        "ItAttachmentDropZone",
        "ItAttachmentChip",
        "ItDeliveryReceipt",
        "ItStatusRow",
        "ItSmartContextMenuGuard",
        "ItSecretInput",
    ] {
        assert!(
            components.iter().any(|c| c["id"] == id),
            "manifest.json missing {id} component"
        );
    }
    let progress_bar = components
        .iter()
        .find(|c| c["id"] == "ItProgressBar")
        .expect("manifest.json missing ItProgressBar");
    assert!(
        progress_bar["variants"]
            .as_array()
            .expect("ItProgressBar variants")
            .iter()
            .any(|v| v == "indeterminate"),
        "ItProgressBar manifest entry missing 'indeterminate' variant"
    );
    assert!(contract_md.contains("- **Agent & Workflows:**"));
    assert!(!contract_md.contains("- **Orchestration:**"));
    assert!(!contract_md.contains("Wave 2"));
    for comp in components {
        let comp_id = comp["id"].as_str().unwrap_or("?");
        let category = comp["category"].as_str().unwrap_or("");
        assert_ne!(
            category, "Orchestration",
            "{comp_id} must use renamed 'Agent & Workflows' category"
        );
        assert!(
            !category.contains("Wave"),
            "{comp_id} category must not contain rollout label: {category}"
        );
        for cls in comp["css_classes"].as_array().expect("css_classes") {
            let raw = cls.as_str().expect("class str");
            let trimmed = raw.strip_prefix('.').unwrap_or(raw);
            assert!(
                defined_classes.contains(trimmed),
                "{comp_id} references undefined class {raw}"
            );
        }
    }
    assert_eq!(
        components
            .iter()
            .filter(|c| c["category"] == "Agent & Workflows")
            .count(),
        20
    );
}

#[test]
fn ts_bridge_is_pure_trusted_types_safe_and_leak_free() {
    let ts_files = render_ts_files(false);
    assert_eq!(ts_files.len(), 9);

    let icons_ts = ts_files.get("icons.ts").expect("icons.ts");
    assert!(icons_ts.contains("createIconSvg"));
    assert!(icons_ts.contains("createItIcon"));
    assert!(icons_ts.contains("createElementNS"));
    assert!(icons_ts.contains("iconTemplateCache"));
    assert!(!icons_ts.contains("innerHTML"));
    assert!(!icons_ts.contains("<title"));

    let apply_ts = ts_files.get("theme_apply.ts").expect("theme_apply.ts");
    for marker in [
        "themeToggleIcon",
        "themeToggleLabel",
        "toggledThemeKind",
        "applyThemeCssVars",
        "applyThemeBundle",
        "cachedStyleEl",
    ] {
        assert!(apply_ts.contains(marker), "theme_apply.ts missing {marker}");
    }
    assert!(
        !apply_ts.contains("createItThemeToggle") && !apply_ts.contains("updateItThemeToggle"),
        "theme_apply.ts must not duplicate toggle factories"
    );
    assert!(!apply_ts.contains("innerHTML"));
    assert!(!apply_ts.contains("title"));

    let tooltip_ts = ts_files.get("tooltip.ts").expect("tooltip.ts");
    for marker in [
        "ItTooltipPlacement",
        "ItTooltipOptions",
        "ItOverlayBoundsSource",
        "resolveItOverlayBoundsRect",
        "collectItOverlayAvoidRects",
        "applyItOverlayBoundsVars",
        "computeItAnchoredOverlayPosition",
        "computeItPointOverlayPosition",
        "ensureItOverlayLayer",
        "data-it-overlay-bounds",
        "data-it-overlay-avoid",
        "handleGlobalBlur",
        "\"blur\"",
        "attachItTooltip",
        "dismissItTooltip",
        "disposeItTooltip",
        "refreshItTooltip",
        "ItTooltipConfig",
        "configureItTooltips",
        "registerItTooltipHost",
        "IT_TOOLTIP_HOST_SHADOW_PAD",
        "IT_TOOLTIP_HOST_SLACK",
        "IT_TOOLTIP_HOST_STAGING_WIDTH",
        "ItTooltipMeasuredSize",
        "measureItTooltipBubble",
        "t === window || t === document || (t instanceof Node && t.contains(activeState.target))",
        "it-tooltip-layer",
    ] {
        assert!(tooltip_ts.contains(marker), "tooltip.ts missing {marker}");
    }
    assert!(!tooltip_ts.contains("innerHTML"));

    assert_primitives_and_context_menu_ts(&ts_files);
    for spec in ALL_ICONS {
        assert!(
            icons_ts.contains(&format!("\"{}\": [", spec.slug)),
            "icons.ts missing slug {}",
            spec.slug
        );
    }

    let ai_files = render_contract_files().expect("ai files");
    let win_drive_needle = format!("{}:\\", "C");
    let win_drive_slash = format!("{}:/Users", "C");
    for (name, content) in ai_files.iter().chain(ts_files.iter()) {
        assert!(!content.contains('\r'), "{name} must be LF-only");
        assert!(content.ends_with('\n'), "{name} must end with newline");
        assert!(
            !content.contains(&win_drive_needle) && !content.contains(&win_drive_slash),
            "{name} leaked local Windows path"
        );
        assert!(
            !content.contains("/Users/") && !content.contains("/home/"),
            "{name} leaked Unix home path"
        );
        let scrubbed = content.replace("http://www.w3.org/2000/svg", "");
        let lower = scrubbed.to_ascii_lowercase();
        assert!(
            !lower.contains("http://") && !lower.contains("https://"),
            "{name} contains forbidden external URL"
        );
    }
}

fn assert_primitives_and_context_menu_ts(ts_files: &std::collections::BTreeMap<String, String>) {
    let primitives_ts = ts_files.get("primitives.ts").expect("primitives.ts");
    for marker in [
        "createItThemeToggle",
        "createItButton",
        "createItIconButton",
        "createItBadge",
        "setItBadgeText",
        "it-badge-text",
        "createItTile",
        "createItSettingRow",
        "createItPageHeader",
        "createItInlineConfirm",
        "createItLevelMeter",
        "resolveItLevelMeterState",
        "createItSlider",
        "snapSliderToDetent",
        "snapSliderToDetents",
        "formatValue",
        "setDisabled",
        "onChange",
        "createItAvatar",
        "createItChip",
        "createItPopover",
        "ResizeObserver",
        "cancelAnimationFrame",
        "disposeItTooltip",
        "ensureItOverlayLayer",
        "resolveItOverlayBoundsRect",
        "collectItOverlayAvoidRects",
        "applyItOverlayBoundsVars",
        "computeItAnchoredOverlayPosition",
        "createItHotkeyInput",
        "formatHotkeyEvent",
        "ItTooltipAttachProps",
    ] {
        assert!(
            primitives_ts.contains(marker),
            "primitives.ts missing {marker}"
        );
    }
    assert!(!primitives_ts.contains("innerHTML"));
    let badge_fn_start = primitives_ts
        .find("export function createItBadge")
        .expect("createItBadge start");
    let badge_fn_end = primitives_ts[badge_fn_start..]
        .find("export function setItBadgeText")
        .expect("setItBadgeText start");
    let badge_fn_body = &primitives_ts[badge_fn_start..badge_fn_start + badge_fn_end];
    assert!(
        !badge_fn_body.contains("document.createTextNode(options.text)"),
        "createItBadge must always wrap text inside .it-badge-text"
    );
    let icon_fn_start = primitives_ts
        .find("export function createItIconButton")
        .expect("createItIconButton start");
    let icon_fn_end = primitives_ts[icon_fn_start..]
        .find("export function createItBadge")
        .expect("createItBadge start");
    let icon_fn_body = &primitives_ts[icon_fn_start..icon_fn_start + icon_fn_end];
    assert!(
        !icon_fn_body.contains("attachOptionalItTooltip"),
        "createItIconButton must not attach a duplicate tooltip"
    );
    let context_menu_ts = ts_files.get("context_menu.ts").expect("context_menu.ts");
    for marker in [
        "openItContextMenu",
        "attachItContextMenu",
        "dismissItContextMenu",
        "ensureItOverlayLayer",
        "resolveItOverlayBoundsRect",
        "collectItOverlayAvoidRects",
        "applyItOverlayBoundsVars",
        "computeItPointOverlayPosition",
        "ResizeObserver",
        "cancelAnimationFrame",
        "it-context-menu",
        "it-menu-item",
    ] {
        assert!(
            context_menu_ts.contains(marker),
            "context_menu.ts missing {marker}"
        );
    }
    assert!(!context_menu_ts.contains("innerHTML"));
}

fn assert_json_keys_sorted(value: &Value) {
    match value {
        Value::Object(map) => {
            let keys: Vec<&str> = map.keys().map(String::as_str).collect();
            assert!(
                keys.windows(2).all(|w| w[0] < w[1]),
                "object keys are not strictly sorted: {keys:?}"
            );
            for v in map.values() {
                assert_json_keys_sorted(v);
            }
        }
        Value::Array(items) => {
            for item in items {
                assert_json_keys_sorted(item);
            }
        }
        _ => {}
    }
}

#[test]
fn canonicalize_json_value_sorts_nested_objects_recursively() {
    let raw = r#"{"z":1,"a":{"d":4,"b":[{"y":2,"x":1},"s"],"c":null},"m":true}"#;
    let parsed: Value = serde_json::from_str(raw).expect("parse unsorted JSON");
    let canonical = canonicalize_json_value(parsed);
    assert_json_keys_sorted(&canonical);
    let serialized = serde_json::to_string(&canonical).expect("serialize canonical JSON");
    assert_eq!(
        serialized,
        r#"{"a":{"b":[{"x":1,"y":2},"s"],"c":null,"d":4},"m":true,"z":1}"#
    );

    let files = render_contract_files().expect("render contract files");
    let manifest_raw = files.get("manifest.json").expect("manifest.json");
    let manifest: Value = serde_json::from_str(manifest_raw).expect("parse manifest.json");
    assert_json_keys_sorted(&manifest);
}

#[test]
fn generated_ts_tooltip_and_primitives_pass_strict_lint() {
    let ts_files = render_ts_files(false);
    let dir = temp_dir("strict-ts-lint");
    for name in [
        "tooltip.ts",
        "primitives.ts",
        "context_menu.ts",
        "theme_apply.ts",
        "theme_types.ts",
    ] {
        let content = ts_files.get(name).expect("generated ts file");
        fs::write(dir.join(name), content.as_bytes()).expect("write generated ts file");
    }

    let cfg = LintConfig {
        legacy_stage: LegacyStage::Strict,
        scan_paths: vec![".".to_string()],
        ..LintConfig::default()
    };
    let report = run_lint(&dir, &cfg).expect("strict lint generated ts");
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(report.scanned_files, 5);
    assert!(
        report.violations.is_empty(),
        "strict lint reported violations:\n{}",
        report.format_text()
    );
    assert_eq!(report.error_count, 0);
    assert_eq!(report.warning_count, 0);
    println!(
        "strict-ts-lint PASS: {} files, {} errors, {} warnings",
        report.scanned_files, report.error_count, report.warning_count
    );
}
