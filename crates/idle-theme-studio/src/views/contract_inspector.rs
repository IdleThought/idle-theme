//! View 7 (`Guardrail Contract Inspector`): live KPIs, `IT001`-`IT012` matrix, and allowlists.

use dioxus::prelude::*;
use idle_theme_check::LintRuleId;
use idle_theme_core::{BUILTIN_SWATCHES, BUILTIN_THEMES};
use idle_theme_css::{DEFINED_IT_CLASSES, DEFINED_IT_VARS};
use idle_theme_dioxus::{
    ItBadge, ItCard, ItDataTable, ItEmptyState, ItKpiTile, ItKpiVariant, ItPanel, ItSearchInput,
    ItSegmented, ItSegmentedOption, ItTabBar, ItTabItem, ItTabVariant, ItTableColumn, ItTableRow,
    ItTone,
};
use idle_theme_icons::{ALL_ICONS, IconGroup, IconId};

use crate::state::{AppProfileId, StudioState};
use crate::views::contract_artifacts::{ArtifactsDigestSection, ProposalProtocolSection};
use crate::views::contract_data::{
    AllowlistAppEntry, ContractInspectorInit, ContractTab, RuleSeverityFilter,
    build_live_contract_snapshot, filter_rules,
};

/// Default route component for View 7 (`Guardrail Contract Inspector`).
#[component]
pub fn ContractInspectorView(state: Signal<StudioState>) -> Element {
    rsx! { ContractInspectorPanel { state, init: ContractInspectorInit::default() } }
}

/// Read-only live guardrail and deterministic manifest audit dashboard powered by `idle-theme-check`.
#[component]
pub fn ContractInspectorPanel(state: Signal<StudioState>, init: ContractInspectorInit) -> Element {
    let snapshot_memo = use_memo(build_live_contract_snapshot);
    let mut active_tab = use_signal(|| init.active_tab);
    let rule_query = use_signal(|| init.rule_query.clone());
    let severity_filter = use_signal(|| init.severity_filter);
    let allowlist_app = use_signal(|| init.allowlist_app);
    let proposal_app = use_signal(|| init.proposal_app);
    let preview_kind = use_signal(|| init.artifact_preview);

    let snapshot = snapshot_memo.read().clone();
    let tab = *active_tab.read();
    let inspect_spacing = state.read().inspect_spacing;
    let wcag_ok = snapshot.wcag.failures.is_empty();
    let comp_label = format!("{} components", snapshot.component_count);
    let wcag_label = if wcag_ok {
        format!(
            "WCAG {}x{} PASS",
            snapshot.wcag.themes_checked, snapshot.wcag.swatches_checked
        )
    } else {
        format!("WCAG FAIL ({})", snapshot.wcag.failures.len())
    };

    let tabs = vec![
        tab_item(ContractTab::All.as_str(), "All"),
        tab_item(
            ContractTab::Rules.as_str(),
            &format!("Rules ({})", LintRuleId::ALL.len()),
        ),
        tab_item(ContractTab::Allowlists.as_str(), "Allowlists (4)"),
        tab_item(ContractTab::Proposal.as_str(), "Stop-and-Propose"),
        tab_item(
            ContractTab::Artifacts.as_str(),
            &format!("Artifacts ({})", snapshot.artifacts.len()),
        ),
    ];

    rsx! {
        div { class: "studio-view-stack",
            ItPanel {
                heading: "Guardrail Contract Inspector".to_string(),
                description: "Live read-only audit dashboard powered directly by idle-theme-check (in-memory manifest generation, IT001-IT012 rules, app allowlists, and SHA-256 digests).".to_string(),
                actions: rsx! {
                    ItBadge {
                        tone: if wcag_ok { ItTone::Safe } else { ItTone::Danger },
                        leading_icon: if wcag_ok { IconId::ShieldCheck } else { IconId::AlertTriangle },
                        "{wcag_label}"
                    }
                    ItBadge { tone: ItTone::Neutral,
                        span { class: "it-num", "{comp_label}" }
                    }
                    if inspect_spacing {
                        span { class: "studio-inspect-chip", "data-it-inspect=\"spacing\"" }
                    }
                },
                div { class: "studio-kpi-grid",
                    ItKpiTile {
                        label: "Canonical Themes".to_string(),
                        value: BUILTIN_THEMES.len().to_string(),
                        delta: "10 dark / 6 light".to_string(),
                    }
                    ItKpiTile {
                        label: "Accent Swatches".to_string(),
                        value: BUILTIN_SWATCHES.len().to_string(),
                        delta: "Polarity-aware AA/AAA".to_string(),
                    }
                    ItKpiTile {
                        label: "Icons / Groups".to_string(),
                        value: format!("{} / {}", ALL_ICONS.len(), IconGroup::ALL.len()),
                        delta: "Monochrome IconId SVGs".to_string(),
                    }
                    ItKpiTile {
                        label: "Defined --it-* Vars".to_string(),
                        value: DEFINED_IT_VARS.len().to_string(),
                        delta: "Prefix --it- enforced".to_string(),
                    }
                    ItKpiTile {
                        label: "Canonical .it-* Classes".to_string(),
                        value: DEFINED_IT_CLASSES.len().to_string(),
                        delta: "Checked by IT007".to_string(),
                    }
                    ItKpiTile {
                        label: "Guardrail Rules".to_string(),
                        value: LintRuleId::ALL.len().to_string(),
                        delta: "IT001-IT012 active".to_string(),
                        variant: if wcag_ok { ItKpiVariant::Safe } else { ItKpiVariant::Danger },
                    }
                }
            }
            ItCard {
                ItTabBar {
                    items: tabs,
                    active_id: tab.as_str().to_string(),
                    variant: ItTabVariant::Pill,
                    aria_label: "Contract inspector sections".to_string(),
                    on_select: move |id: String| active_tab.set(ContractTab::from_str_id(&id)),
                }
            }
            if tab.shows(ContractTab::Rules) {
                RuleMatrixSection { rule_query, severity_filter }
            }
            if tab.shows(ContractTab::Allowlists) {
                AllowlistSection { allowlists: snapshot.allowlists.clone(), allowlist_app }
            }
            if tab.shows(ContractTab::Proposal) {
                ProposalProtocolSection { state, proposal_app }
            }
            if tab.shows(ContractTab::Artifacts) {
                ArtifactsDigestSection { state, snapshot, preview_kind }
            }
        }
    }
}

#[component]
fn RuleMatrixSection(
    mut rule_query: Signal<String>,
    mut severity_filter: Signal<RuleSeverityFilter>,
) -> Element {
    let query = rule_query.read().clone();
    let sev = *severity_filter.read();
    let filtered = filter_rules(&query, sev);
    let columns = vec![
        col("code", "Rule", false),
        col("slug", "Slug", false),
        col("severity", "Default Severity", false),
        col("scope", "Enforcement Scope", false),
        col("rationale", "Rationale", false),
        col("escape", "Allowlist / Config", false),
    ];
    let rows: Vec<ItTableRow> = filtered
        .iter()
        .map(|meta| ItTableRow {
            id: meta.rule.as_str().to_string(),
            cells: vec![
                meta.rule.as_str().to_string(),
                meta.rule.slug().to_string(),
                meta.default_severity.to_string(),
                meta.scope.to_string(),
                meta.rationale.to_string(),
                meta.escape_hatch.to_string(),
            ],
            is_child: false,
            expandable: false,
            expanded: false,
        })
        .collect();
    let sev_opts = vec![
        seg("all", "All (12)"),
        seg("error", "Error (11)"),
        seg("warn", "Warn (IT009)"),
    ];

    let rules_label = format!("{} / {} rules", rows.len(), LintRuleId::ALL.len());
    rsx! {
        ItCard {
            heading: "Guardrail Rule Matrix (IT001-IT012)".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Neutral,
                    span { class: "it-num", "{rules_label}" }
                }
            },
            div { class: "studio-stack-sm",
                div { class: "studio-sim-controls",
                    ItSearchInput {
                        value: query,
                        placeholder: "Filter rules by code, slug, scope, or rationale...".to_string(),
                        aria_label: "Filter guardrail rules".to_string(),
                        oninput: move |evt: FormEvent| rule_query.set(evt.value()),
                        on_clear: move |_| rule_query.set(String::new()),
                    }
                    ItSegmented {
                        options: sev_opts,
                        value: sev.as_str().to_string(),
                        aria_label: "Rule severity filter".to_string(),
                        on_change: move |val: String| {
                            severity_filter.set(RuleSeverityFilter::from_str_id(&val));
                        },
                    }
                }
                ItDataTable {
                    columns,
                    rows,
                    sticky_header: true,
                    empty: rsx! {
                        ItEmptyState {
                            icon: IconId::Search,
                            heading: "No guardrail rules match".to_string(),
                            description: "Clear the search query or switch the severity filter back to All (12).".to_string(),
                        }
                    },
                }
            }
        }
    }
}

#[component]
fn AllowlistSection(
    allowlists: Vec<AllowlistAppEntry>,
    mut allowlist_app: Signal<Option<AppProfileId>>,
) -> Element {
    let selected = *allowlist_app.read();
    let mut tabs = vec![tab_item("all", "All 4 Apps")];
    for app in AppProfileId::ALL {
        tabs.push(tab_item(app.as_str(), app.as_str()));
    }
    let active_id = selected.map_or("all", AppProfileId::as_str).to_string();
    let visible: Vec<AllowlistAppEntry> = allowlists
        .into_iter()
        .filter(|entry| selected.is_none() || selected == Some(entry.app))
        .collect();

    rsx! {
        ItCard {
            heading: "Per-App Allowlisted Domain Namespaces".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Accent, "manifest.json + spec 002" }
            },
            div { class: "studio-stack-sm",
                ItTabBar {
                    items: tabs,
                    active_id,
                    variant: ItTabVariant::Underline,
                    aria_label: "Allowlist app filter".to_string(),
                    on_select: move |id: String| {
                        let next = AppProfileId::ALL.into_iter().find(|p| p.as_str() == id);
                        allowlist_app.set(next);
                    },
                }
                div { class: "studio-contract-grid",
                    for entry in visible {
                        {
                            let entry_count = format!("{} entries", entry.manifest_vars.len());
                            rsx! {
                                ItCard {
                                    key: "{entry.app.as_str()}",
                                    heading: entry.app.as_str().to_string(),
                                    actions: rsx! {
                                        ItBadge { tone: ItTone::Neutral,
                                            span { class: "it-num", "{entry_count}" }
                                        }
                                    },
                                    div { class: "studio-stack-sm",
                                        p { class: "studio-mono", "{entry.file_scope}" }
                                        p { class: "it-panel-desc", "{entry.guardrail_note}" }
                                        div { class: "studio-chip-wrap",
                                            for var in &entry.manifest_vars {
                                                span { key: "{var}", class: "studio-var-chip", "{var}" }
                                            }
                                        }
                                        if !entry.domain_vars.is_empty() {
                                            div { class: "studio-stack-sm",
                                                span { class: "studio-popover-title",
                                                    "domain_nikke.css ({entry.domain_vars.len()} vars)"
                                                }
                                                div { class: "studio-chip-wrap",
                                                    for var in entry.domain_vars {
                                                        span { key: "{var}", class: "studio-var-chip", "{var}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn tab_item(id: &str, label: &str) -> ItTabItem {
    ItTabItem {
        id: id.to_string(),
        label: label.to_string(),
        icon: None,
        count: None,
        disabled: false,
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

fn col(key: &str, label: &str, numeric: bool) -> ItTableColumn {
    ItTableColumn {
        key: key.to_string(),
        label: label.to_string(),
        sortable: false,
        numeric,
    }
}
