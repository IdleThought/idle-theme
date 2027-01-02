//! View 5 side-by-side scoped panes: `Comfortable` dashboard vs `Compact` media layout.

use dioxus::prelude::*;
use idle_theme_core::Density;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItContextualStrip, ItDensityZone,
    ItDrawer, ItDrawerMode, ItDrawerSide, ItIconButton, ItIconButtonVariant, ItInput, ItKpiTile,
    ItKpiVariant, ItList, ItListRow, ItMediaFrame, ItNavGroup, ItNavItem, ItProgressBar,
    ItProgressSize, ItSearchInput, ItSidebar, ItStatusFooter, ItStripVariant, ItTable, ItTone,
    ItTopBar,
};
use idle_theme_icons::IconId;

/// Left pane — `Comfortable` desktop dashboard chrome (`ItDensityZone { density: Density::Comfortable }`).
#[component]
pub fn ComfortableDashboardPane(
    glass_attr: Option<&'static str>,
    inspect_spacing: bool,
    mut sidebar_collapsed: Signal<bool>,
) -> Element {
    let mut filter_text = use_signal(String::new);
    let mut note_text = use_signal(|| "Production cluster profile".to_string());
    let rows = [
        ("n1", "alpha-01", "28.4%", "11.2 ms"),
        ("n2", "beta-02", "41.0%", "14.8 ms"),
        ("n3", "gamma-03", "19.7%", "9.6 ms"),
    ];
    let pane_label = glass_attr.unwrap_or("global");

    rsx! {
        ItDensityZone { density: Density::Comfortable,
            div { class: "studio-shell-preview", "data-it-glass": glass_attr,
                if inspect_spacing {
                    div { class: "studio-lab-chip-bar",
                        span { class: "studio-inspect-chip", "zone: comfortable" }
                        span { class: "studio-inspect-chip", "topbar: 52px" }
                        span { class: "studio-inspect-chip", "control: 34px" }
                        span { class: "studio-inspect-chip", "card-pad: 16px" }
                        span { class: "studio-inspect-chip", "row: 38px" }
                        span { class: "studio-inspect-chip", "glass: {pane_label}" }
                    }
                }
                ItTopBar {
                    sticky: false,
                    start: rsx! {
                        span { class: "it-card-title", "Comfortable Dashboard" }
                        ItBadge { tone: ItTone::Accent, "52px bar" }
                    },
                    end: rsx! {
                        ItButton { variant: ItButtonVariant::Primary, "Deploy" }
                    },
                }
                div { class: "studio-shell-preview-body",
                    ItSidebar {
                        collapsed: *sidebar_collapsed.read(),
                        aria_label: "Comfortable preview nav".to_string(),
                        on_toggle_collapse: move |_| {
                            let next = !*sidebar_collapsed.read();
                            sidebar_collapsed.set(next);
                        },
                        ItNavGroup { label: "Cluster".to_string(),
                            ItNavItem { label: "Overview".to_string(), icon: IconId::LayoutGrid, active: true, collapsed: *sidebar_collapsed.read() }
                            ItNavItem { label: "Metrics".to_string(), icon: IconId::Activity, collapsed: *sidebar_collapsed.read() }
                            ItNavItem { label: "Alerts".to_string(), icon: IconId::AlertTriangle, collapsed: *sidebar_collapsed.read() }
                        }
                    }
                    div { class: "studio-shell-preview-main",
                        div { class: "studio-kpi-grid",
                            ItKpiTile { label: "Equity".to_string(), value: "$42,180.40".to_string(), delta: "+2.4%".to_string(), variant: ItKpiVariant::Safe }
                            ItKpiTile { label: "Availability".to_string(), value: "99.94%".to_string(), delta: "30d SLA".to_string(), variant: ItKpiVariant::Bordered }
                            ItKpiTile { label: "P95 Latency".to_string(), value: "14.2 ms".to_string(), delta: "target < 20ms".to_string() }
                        }
                        div { class: "studio-gallery-row",
                            ItSearchInput {
                                value: filter_text.read().clone(),
                                placeholder: "Search nodes (34px parity)...".to_string(),
                                aria_label: "Search dashboard nodes".to_string(),
                                oninput: move |evt: FormEvent| filter_text.set(evt.value()),
                                on_clear: move |_| filter_text.set(String::new()),
                            }
                            ItButton { variant: ItButtonVariant::Primary, leading_icon: IconId::Plus, "Add" }
                            ItIconButton { icon: IconId::Refresh, aria_label: "Refresh dashboard".to_string(), variant: ItIconButtonVariant::Default }
                        }
                        ItCard { heading: "Active Nodes (38px Rows)".to_string(),
                            ItTable { aria_label: "Active nodes".to_string(),
                                thead {
                                    tr {
                                        th { scope: "col", "Node" }
                                        th { scope: "col", class: "it-num", "CPU" }
                                        th { scope: "col", class: "it-num", "RTT" }
                                    }
                                }
                                tbody {
                                    for (id, node, cpu, rtt) in rows {
                                        tr { key: "{id}",
                                            td { "{node}" }
                                            td { class: "it-num", "{cpu}" }
                                            td { class: "it-num", "{rtt}" }
                                        }
                                    }
                                }
                            }
                            ItInput {
                                id: "lab-comfortable-note".to_string(),
                                value: note_text.read().clone(),
                                aria_label: "Cluster profile note".to_string(),
                                leading_icon: IconId::ScrollText,
                                oninput: move |evt: FormEvent| note_text.set(evt.value()),
                            }
                        }
                    }
                }
                ItStatusFooter {
                    start: rsx! { span { "256px rail / 28px footer" } },
                    end: rsx! { span { class: "it-num", "glass: {pane_label}" } },
                }
            }
        }
    }
}

/// Right pane — `Compact` low-chrome media layout (`ItDensityZone { density: Density::Compact }`).
#[component]
pub fn CompactMediaPane(
    glass_attr: Option<&'static str>,
    inspect_spacing: bool,
    mut drawer_open: Signal<bool>,
) -> Element {
    let mut playing = use_signal(|| true);
    let pane_label = glass_attr.unwrap_or("global");
    let queue_items = [
        ("Keynote Replay", "04:18 | Host"),
        ("Design Walkthrough", "11:05 | Peer 2"),
        ("Audio Test Loop", "01:42 | Peer 3"),
    ];

    rsx! {
        ItDensityZone { density: Density::Compact,
            div { class: "studio-shell-preview", "data-it-glass": glass_attr,
                if inspect_spacing {
                    div { class: "studio-lab-chip-bar",
                        span { class: "studio-inspect-chip", "zone: compact" }
                        span { class: "studio-inspect-chip", "topbar: 44px" }
                        span { class: "studio-inspect-chip", "control: 28px" }
                        span { class: "studio-inspect-chip", "icon-sm: 24px" }
                        span { class: "studio-inspect-chip", "card-pad: 12px" }
                        span { class: "studio-inspect-chip", "viewport: crisp" }
                    }
                }
                ItTopBar {
                    sticky: false,
                    compact: true,
                    start: rsx! {
                        span { class: "it-card-title", "Room: sync-alpha" }
                        ItBadge { tone: ItTone::Safe, leading_dot: true, pulse: true, live: true, "Live" }
                    },
                    end: rsx! {
                        ItIconButton {
                            icon: if *playing.read() { IconId::Pause } else { IconId::Play },
                            aria_label: if *playing.read() { "Pause room".to_string() } else { "Play room".to_string() },
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Ghost,
                            onclick: move |_| {
                                let next = !*playing.read();
                                playing.set(next);
                            },
                        }
                        ItIconButton {
                            icon: IconId::Users,
                            aria_label: "Room participants".to_string(),
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Ghost,
                        }
                        ItIconButton {
                            icon: IconId::PanelLeft,
                            aria_label: "Toggle queue drawer".to_string(),
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Default,
                            active: *drawer_open.read(),
                            expanded: Some(*drawer_open.read()),
                            onclick: move |_| {
                                let next = !*drawer_open.read();
                                drawer_open.set(next);
                            },
                        }
                    },
                }
                ItContextualStrip {
                    variant: ItStripVariant::Accent,
                    leading_icon: IconId::Tv,
                    live: true,
                    actions: rsx! {
                        ItBadge { tone: ItTone::Neutral,
                            span { class: "it-num", "drift 0.02s" }
                        }
                    },
                    span { "Synced media chrome (36px strip | {pane_label} shell)" }
                }
                div { class: "studio-lab-drawer-shell",
                    div { class: "studio-lab-media-col",
                        ItMediaFrame {
                            heading: "Synced Playback Viewport".to_string(),
                            status: rsx! { ItBadge { tone: ItTone::Safe, "Crisp 0px" } },
                            actions: rsx! {
                                ItIconButton { icon: IconId::ArrowLeft, aria_label: "Previous item".to_string(), size: ItButtonSize::Sm, variant: ItIconButtonVariant::Ghost }
                                ItIconButton { icon: IconId::ArrowRight, aria_label: "Next item".to_string(), size: ItButtonSize::Sm, variant: ItIconButtonVariant::Ghost }
                            },
                            div { class: "studio-media-viewport",
                                ItBadge { tone: ItTone::Neutral, "data-it-glass=\"crisp\"" }
                                span { class: "it-settings-meta", "Maximizes viewport area with minimal chrome and zero compositor blur." }
                            }
                            div { class: "studio-media-bar",
                                span { class: "it-num studio-mono", "02:14 / 04:18" }
                                ItProgressBar { value_pct: 52.0, size: ItProgressSize::Sm, tone: ItTone::Accent, aria_label: "Playback progress".to_string() }
                            }
                        }
                    }
                    ItDrawer {
                        open: *drawer_open.read(),
                        heading: "Queue (3)".to_string(),
                        mode: ItDrawerMode::Push,
                        side: ItDrawerSide::Right,
                        on_close: move |_| drawer_open.set(false),
                        ItList {
                            for (idx, (title, meta)) in queue_items.into_iter().enumerate() {
                                ItListRow {
                                    key: "{title}",
                                    primary: title.to_string(),
                                    secondary: meta.to_string(),
                                    active: idx == 0,
                                    meta: rsx! {
                                        ItIconButton {
                                            icon: IconId::GripVertical,
                                            aria_label: format!("Reorder {title}"),
                                            size: ItButtonSize::Sm,
                                            variant: ItIconButtonVariant::Ghost,
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
