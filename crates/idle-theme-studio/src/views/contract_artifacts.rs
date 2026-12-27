//! Stop-and-Propose template and deterministic artifact SHA-256 viewer for View 7.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard, ItDataTable,
    ItKeyValueItem, ItKeyValueStrip, ItSegmented, ItSegmentedOption, ItTableColumn, ItTableRow,
    ItTextarea, ItTone,
};
use idle_theme_icons::IconId;

use crate::snippets::format_proposal_template;
use crate::state::{AppProfileId, StudioState};
use crate::views::contract_data::{
    ArtifactPreviewKind, LiveContractSnapshot, artifact_excerpt, format_checksum_manifest,
};

const MANIFEST_EXCERPT_LINES: usize = 120;

/// Displays the verbatim `[IDLE-THEME PROPOSAL]` block with one-click copy.
#[component]
pub fn ProposalProtocolSection(
    mut state: Signal<StudioState>,
    mut proposal_app: Signal<AppProfileId>,
) -> Element {
    let app = *proposal_app.read();
    let template = format_proposal_template(app.as_str());
    let copy_template = template.clone();
    let app_opts: Vec<ItSegmentedOption> = AppProfileId::ALL
        .into_iter()
        .map(|p| seg(p.as_str(), p.as_str()))
        .collect();

    rsx! {
        ItCard {
            heading: "Stop-and-Propose Protocol ([IDLE-THEME PROPOSAL])".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Warn, "Mandatory AI Gate" }
                ItButton {
                    variant: ItButtonVariant::Primary,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::Copy,
                    onclick: move |_| {
                        state.write().trigger_copy("Stop-and-Propose template", copy_template.clone());
                    },
                    "Copy Proposal Template"
                }
            },
            div { class: "studio-stack-sm",
                div { class: "studio-sim-controls",
                    p { class: "it-panel-desc",
                        "Agents must stop before inventing bespoke CSS, raw hex/px, inline SVGs, or emoji icons, and emit this exact template from ai/AI_UI_CONTRACT.md."
                    }
                    ItSegmented {
                        options: app_opts,
                        value: app.as_str().to_string(),
                        aria_label: "Proposal consuming app".to_string(),
                        on_change: move |val: String| {
                            if let Some(found) = AppProfileId::ALL.into_iter().find(|p| p.as_str() == val) {
                                proposal_app.set(found);
                            }
                        },
                    }
                }
                ItTextarea {
                    value: template,
                    readonly: true,
                    rows: 9,
                    aria_label: "IDLE-THEME PROPOSAL template".to_string(),
                }
            }
        }
    }
}

/// Displays all 8 deterministic `ai/` and `ts/` artifacts with live SHA-256 digests and previews.
#[component]
pub fn ArtifactsDigestSection(
    mut state: Signal<StudioState>,
    snapshot: LiveContractSnapshot,
    mut preview_kind: Signal<ArtifactPreviewKind>,
) -> Element {
    let preview = *preview_kind.read();
    let checksum_text = format_checksum_manifest(&snapshot.artifacts);
    let md_for_copy = snapshot.contract_md.clone();
    let json_for_copy = snapshot.manifest_json.clone();
    let kv_items = vec![
        kv("Artifacts", &snapshot.artifacts.len().to_string(), true),
        kv("Generation Mode", "In-memory (zero disk writes)", false),
        kv(
            "Theme WCAG Range",
            &format!(
                "{:.2}-{:.2}:1",
                snapshot.wcag.min_theme_ratio, snapshot.wcag.max_theme_ratio
            ),
            true,
        ),
        kv(
            "Swatch WCAG Range",
            &format!(
                "{:.2}-{:.2}:1",
                snapshot.wcag.min_swatch_ratio, snapshot.wcag.max_swatch_ratio
            ),
            true,
        ),
    ];
    let columns = vec![
        col("path", "Artifact Path", false),
        col("sha256", "SHA-256 Digest (In-Memory)", false),
        col("lines", "Lines", true),
        col("bytes", "Bytes", true),
        col("status", "Status", false),
    ];
    let rows: Vec<ItTableRow> = snapshot
        .artifacts
        .iter()
        .map(|entry| ItTableRow {
            id: entry.path.clone(),
            cells: vec![
                entry.path.clone(),
                entry.sha256.clone(),
                entry.lines.to_string(),
                entry.bytes.to_string(),
                "In-Memory Match".to_string(),
            ],
            is_child: false,
            expandable: false,
            expanded: false,
        })
        .collect();
    let preview_opts = vec![
        seg(ArtifactPreviewKind::None.as_str(), "Digest Summary"),
        seg(
            ArtifactPreviewKind::ContractMd.as_str(),
            "AI_UI_CONTRACT.md",
        ),
        seg(ArtifactPreviewKind::ManifestJson.as_str(), "manifest.json"),
    ];

    rsx! {
        div { class: "studio-stack-md",
            ItCard {
                heading: format!("Deterministic Artifacts & SHA-256 Digests ({})", snapshot.artifacts.len()),
                actions: rsx! {
                    ItBadge { tone: ItTone::Safe, leading_icon: IconId::Check, "Deterministic" }
                },
                div { class: "studio-stack-sm",
                    ItKeyValueStrip { items: kv_items }
                    ItDataTable { columns, rows, sticky_header: true }
                    div { class: "studio-sim-controls",
                        ItButtonGroup { aria_label: "Copy contract artifacts".to_string(),
                            ItButton {
                                variant: ItButtonVariant::Primary,
                                size: ItButtonSize::Sm,
                                leading_icon: IconId::Copy,
                                onclick: move |_| {
                                    state.write().trigger_copy("SHA-256 manifest", checksum_text.clone());
                                },
                                "Copy SHA-256 Manifest"
                            }
                            ItButton {
                                variant: ItButtonVariant::Default,
                                size: ItButtonSize::Sm,
                                leading_icon: IconId::Copy,
                                onclick: move |_| {
                                    state.write().trigger_copy("AI_UI_CONTRACT.md", md_for_copy.clone());
                                },
                                "Copy AI_UI_CONTRACT.md"
                            }
                            ItButton {
                                variant: ItButtonVariant::Default,
                                size: ItButtonSize::Sm,
                                leading_icon: IconId::Copy,
                                onclick: move |_| {
                                    state.write().trigger_copy("manifest.json", json_for_copy.clone());
                                },
                                "Copy manifest.json"
                            }
                        }
                        ItSegmented {
                            options: preview_opts,
                            value: preview.as_str().to_string(),
                            aria_label: "Raw artifact preview".to_string(),
                            on_change: move |val: String| {
                                preview_kind.set(ArtifactPreviewKind::from_str_id(&val));
                            },
                        }
                    }
                }
            }
            if preview != ArtifactPreviewKind::None {
                RawArtifactPreviewCard { state, snapshot, preview }
            }
        }
    }
}

#[component]
fn RawArtifactPreviewCard(
    mut state: Signal<StudioState>,
    snapshot: LiveContractSnapshot,
    preview: ArtifactPreviewKind,
) -> Element {
    let (label, target_path, full_content, excerpt, line_count) = match preview {
        ArtifactPreviewKind::ContractMd => (
            "AI_UI_CONTRACT.md",
            "ai/AI_UI_CONTRACT.md",
            snapshot.contract_md.clone(),
            snapshot.contract_md.clone(),
            snapshot.contract_md.lines().count(),
        ),
        ArtifactPreviewKind::ManifestJson => (
            "manifest.json",
            "ai/manifest.json",
            snapshot.manifest_json.clone(),
            artifact_excerpt(&snapshot.manifest_json, MANIFEST_EXCERPT_LINES),
            snapshot.manifest_json.lines().count(),
        ),
        ArtifactPreviewKind::None => return rsx! {},
    };
    let sha = snapshot
        .artifacts
        .iter()
        .find(|a| a.path == target_path)
        .map(|a| a.sha256.clone())
        .unwrap_or_default();
    let copy_label = format!("Copy Full {label}");
    let btn_label = copy_label.clone();

    rsx! {
        ItCard {
            heading: format!("Raw Preview: {target_path}"),
            actions: rsx! {
                ItBadge { tone: ItTone::Neutral,
                    span { class: "it-num", "{line_count} lines" }
                }
                ItBadge { tone: ItTone::Info,
                    span { class: "studio-mono", "{sha}" }
                }
                ItButton {
                    variant: ItButtonVariant::Default,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::Copy,
                    onclick: move |_| {
                        state.write().trigger_copy(copy_label.clone(), full_content.clone());
                    },
                    "{btn_label}"
                }
            },
            ItTextarea {
                value: excerpt,
                readonly: true,
                rows: 16,
                aria_label: format!("Raw preview of {target_path}"),
            }
        }
    }
}

fn seg(value: &str, label: &str) -> ItSegmentedOption {
    ItSegmentedOption {
        value: value.to_string(),
        label: label.to_string(),
        icon: None,
        disabled: false,
    }
}

fn kv(key: &str, value: &str, numeric: bool) -> ItKeyValueItem {
    ItKeyValueItem {
        key: key.to_string(),
        value: value.to_string(),
        numeric,
    }
}

fn col(key: &str, label: &str, numeric: bool) -> ItTableColumn {
    ItTableColumn {
        key: key.to_string(),
        label: label.to_string(),
        sortable: false,
        numeric,
    }
}
