//! View 7 (`Guardrail Contract Inspector`): live KPIs, `IT001`-`IT023` matrix, and namespaces.

use dioxus::prelude::*;
use idle_theme_check::LintRuleId;
use idle_theme_core::{BUILTIN_SWATCHES, BUILTIN_THEMES};
use idle_theme_css::{DEFINED_IT_CLASSES, DEFINED_IT_VARS};
use idle_theme_dioxus::{
    ItBadge, ItCard, ItCardVariant, ItEmptyState, ItKpiTile, ItKpiVariant, ItSearchInput,
    ItSegmented, ItSegmentedOption, ItTabBar, ItTabItem, ItTabVariant, ItTable, ItTone,
};
use idle_theme_icons::{ALL_ICONS, IconGroup, IconId};

use crate::state::StudioState;
use crate::views::contract_artifacts::{ArtifactsDigestSection, ProposalProtocolSection};
use crate::views::contract_data::{
    ContractInspectorInit, ContractTab, DomainNamespaceEntry, GUARDRAIL_RULES, RuleSeverityFilter,
    filter_rules, shared_live_contract_snapshot,
};

const ALLOWLIST_CONFIG_KEYS: &[&str] = &[
    "allow_vars",
    "allow_var_prefixes",
    "allow_domain_files",
    "allow_layout_files",
    "allow_long_files",
    "idle-theme-allow: IT01X",
];

/// Default route component for View 7 (`Guardrail Contract Inspector`).
#[component]
pub fn ContractInspectorView(state: Signal<StudioState>) -> Element {
    rsx! { ContractInspectorPanel { state, init: ContractInspectorInit::default() } }
}

/// Read-only live guardrail and deterministic manifest audit dashboard powered by `idle-theme-check`.
#[component]
pub fn ContractInspectorPanel(state: Signal<StudioState>, init: ContractInspectorInit) -> Element {
    let snapshot = shared_live_contract_snapshot();
    let mut active_tab = use_signal(|| init.active_tab);
    let rule_query = use_signal(|| init.rule_query.clone());
    let severity_filter = use_signal(|| init.severity_filter);
    let namespace_filter = use_signal(|| init.namespace_filter.clone());
    let proposal_app_id = use_signal(|| init.proposal_app_id.clone());
    let preview_kind = use_signal(|| init.artifact_preview);

    let tab = *active_tab.read();
    let inspect_spacing = *use_memo(move || state.read().inspect_spacing).read();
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
        tab_item(
            ContractTab::Namespaces.as_str(),
            &format!("Namespaces ({})", snapshot.namespaces.len()),
        ),
        tab_item(ContractTab::Proposal.as_str(), "Stop-and-Propose"),
        tab_item(
            ContractTab::Artifacts.as_str(),
            &format!("Artifacts ({})", snapshot.artifacts.len()),
        ),
    ];

    rsx! {
        div { class: "studio-view-stack",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Guardrail Contract Inspector".to_string(),
                subtitle: "Live read-only audit dashboard powered directly by idle-theme-check (in-memory manifest generation, IT001-IT023 rules, optional namespaces, and SHA-256 digests).".to_string(),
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
                        delta: "IT001-IT023 active".to_string(),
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
            if tab.shows(ContractTab::Namespaces) {
                DomainNamespacesSection { namespaces: snapshot.namespaces.clone(), namespace_filter }
            }
            if tab.shows(ContractTab::Proposal) {
                ProposalProtocolSection { state, proposal_app_id }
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
    let total_count = GUARDRAIL_RULES.len();
    let warn_count = GUARDRAIL_RULES.iter().filter(|m| m.matches_warn).count();
    let err_count = total_count.saturating_sub(warn_count);
    let sev_opts = vec![
        seg("all", &format!("All ({total_count})")),
        seg("error", &format!("Error ({err_count})")),
        seg("warn", &format!("Warn ({warn_count})")),
    ];

    let rules_label = format!("{} / {total_count} rules", filtered.len());
    rsx! {
        ItCard {
            heading: "Guardrail Rule Matrix (IT001-IT023)".to_string(),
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
                if filtered.is_empty() {
                    ItEmptyState {
                        icon: IconId::Search,
                        heading: "No guardrail rules match".to_string(),
                        description: format!("Clear the search query or switch the severity filter back to All ({total_count})."),
                    }
                } else {
                    ItTable { sticky_header: true, aria_label: "Guardrail rules".to_string(),
                        thead {
                            tr {
                                th { scope: "col", "Rule" }
                                th { scope: "col", "Slug" }
                                th { scope: "col", "Default Severity" }
                                th { scope: "col", "Enforcement Scope" }
                                th { scope: "col", "Rationale" }
                                th { scope: "col", "Allowlist / Config" }
                            }
                        }
                        tbody {
                            for meta in filtered {
                                tr { key: "{meta.rule.as_str()}",
                                    td { "{meta.rule.as_str()}" }
                                    td { "{meta.rule.slug()}" }
                                    td { "{meta.default_severity}" }
                                    td { "{meta.scope}" }
                                    td { "{meta.rationale}" }
                                    td { "{meta.escape_hatch}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DomainNamespacesSection(
    namespaces: Vec<DomainNamespaceEntry>,
    mut namespace_filter: Signal<Option<String>>,
) -> Element {
    let selected = namespace_filter.read().clone();
    let mut tabs = vec![tab_item("all", "All")];
    for entry in &namespaces {
        tabs.push(tab_item(&entry.namespace_id, &entry.namespace_id));
    }
    let active_id = selected.as_deref().unwrap_or("all").to_string();
    let visible: Vec<DomainNamespaceEntry> = namespaces
        .into_iter()
        .filter(|entry| {
            selected
                .as_deref()
                .is_none_or(|sel| sel == entry.namespace_id)
        })
        .collect();

    rsx! {
        ItCard {
            heading: "Optional Series Namespaces & Allowlists".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Accent, "manifest.json" }
            },
            div { class: "studio-stack-sm",
                ItTabBar {
                    items: tabs,
                    active_id,
                    variant: ItTabVariant::Underline,
                    aria_label: "Namespace filter".to_string(),
                    on_select: move |id: String| {
                        let next = (id != "all").then_some(id);
                        namespace_filter.set(next);
                    },
                }
                div { class: "studio-contract-grid",
                    for entry in visible {
                        {
                            let entry_count = format!("{} vars", entry.vars.len());
                            rsx! {
                                ItCard {
                                    key: "{entry.namespace_id}",
                                    heading: entry.namespace_id.clone(),
                                    actions: rsx! {
                                        ItBadge { tone: ItTone::Neutral,
                                            span { class: "it-num", "{entry_count}" }
                                        }
                                    },
                                    div { class: "studio-stack-sm",
                                        p { class: "it-panel-desc", "{entry.description}" }
                                        div { class: "studio-chip-wrap",
                                            for var in &entry.vars {
                                                span { key: "{var}", class: "studio-var-chip", "{var}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    ItCard {
                        heading: "Per-App .idle-theme-check.toml Allowlists".to_string(),
                        actions: rsx! {
                            ItBadge { tone: ItTone::Info, "Consumer Config" }
                        },
                        div { class: "studio-stack-sm",
                            p { class: "it-panel-desc",
                                "App-specific domain variables and targeted rule exemptions belong in each consuming repository's .idle-theme-check.toml or inline suppression comments."
                            }
                            div { class: "studio-chip-wrap",
                                for key in ALLOWLIST_CONFIG_KEYS {
                                    span { key: "{key}", class: "studio-var-chip", "{key}" }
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
