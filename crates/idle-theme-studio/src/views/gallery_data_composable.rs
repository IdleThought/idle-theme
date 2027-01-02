//! View 3 Category D companion cards: badges, progress, chart frame, signal entities, status rows, Markdown.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAvatar, ItAvatarSize, ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItChartFrame,
    ItChartLegend, ItChartLegendEntry, ItChartYAxis, ItChip, ItIcon, ItKeyValueItem,
    ItKeyValueStrip, ItLevelMeter, ItLevelMeterSize, ItLevelMeterState, ItMarkdownView,
    ItProgressBar, ItProgressSegment, ItProgressSize, ItSegmented, ItSegmentedOption, ItSlider,
    ItStatusDot, ItStatusRow, ItStatusRowState, ItTableAlign, ItTone,
};
use idle_theme_icons::{IconId, IconSize};

use crate::clipboard::{ClipboardResult, copy_text_to_clipboard};
use crate::views::gallery::GalleryControls;

const SERIES_POINTS: [&str; 3] = [
    "0,58 50,44 100,48 150,24 200,30 250,14 300,20",
    "0,64 50,56 100,42 150,38 200,34 250,28 300,22",
    "0,50 50,52 100,46 150,40 200,44 250,36 300,32",
];

const SAMPLE_MARKDOWN: &str = "\
### Markdown Renderer Specimen

This view renders **bold**, *italic*, ~~strikethrough~~, `inline_code`, and a [safe link](#markdown-demo).

> Strict zero-`dangerous_inner_html` rendering with sanitized links and logical table alignment.

```rust
pub fn verify_status(passed: usize, total: usize) -> bool {
    passed == total && total > 0
}
```

| Gate | Status | Count |
| :--- | :---: | ---: |
| Format | PASS | 1 |
| Clippy | PASS | 2 |
| WCAG | PASS | 16 |
";

/// Status dots, 7 badge tones, progress bars, and key-value strip showcase (`Data & Media`).
#[component]
pub fn BadgesAndProgressCard() -> Element {
    let tones = [
        (ItTone::Neutral, "Neutral", false, false, false),
        (ItTone::Accent, "Accent", false, false, false),
        (ItTone::Safe, "Safe Live", true, true, true),
        (ItTone::Warn, "Warn", true, false, false),
        (ItTone::Danger, "Danger", true, true, false),
        (ItTone::Info, "Info", false, false, false),
        (ItTone::Muted, "Muted", false, false, false),
    ];
    let kv_items = vec![
        kv("Region", "us-east-1", false),
        kv("RTT", "12.40 ms", true),
        kv("Uptime", "99.98%", true),
        kv("Peers", "42", true),
    ];

    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard { heading: "ItStatusDot & ItBadge (7 Tones)".to_string(),
                div { class: "studio-stack-sm",
                    div { class: "studio-gallery-row",
                        ItStatusDot { tone: ItTone::Safe, pulse: true, aria_label: "Online".to_string() }
                        ItStatusDot { tone: ItTone::Warn, aria_label: "Warning".to_string() }
                        ItStatusDot { tone: ItTone::Danger, aria_label: "Error".to_string() }
                        ItStatusDot { tone: ItTone::Info, aria_label: "Syncing".to_string() }
                        ItStatusDot { tone: ItTone::Muted, aria_label: "Offline".to_string() }
                    }
                    div { class: "studio-gallery-row",
                        for (tone, label, dot, pulse, live) in tones {
                            ItBadge {
                                key: "{label}",
                                tone,
                                leading_dot: dot,
                                pulse,
                                live,
                                uppercase: live,
                                "{label}"
                            }
                        }
                    }
                }
            }
            ItCard { heading: "ItProgressBar & ItKeyValueStrip".to_string(),
                div { class: "studio-stack-sm",
                    ItProgressBar { value_pct: 68.0, size: ItProgressSize::Sm, tone: ItTone::Accent, aria_label: "Small progress".to_string() }
                    ItProgressBar { value_pct: 82.0, size: ItProgressSize::Md, tone: ItTone::Safe, aria_label: "Medium progress".to_string() }
                    ItProgressBar { indeterminate: true, size: ItProgressSize::Sm, tone: ItTone::Info, aria_label: "Indeterminate progress".to_string() }
                    ItProgressBar {
                        size: ItProgressSize::Lg,
                        aria_label: "Multi-segment capacity".to_string(),
                        segments: vec![
                            ItProgressSegment { pct: 45.0, tone: ItTone::Safe },
                            ItProgressSegment { pct: 25.0, tone: ItTone::Accent },
                            ItProgressSegment { pct: 15.0, tone: ItTone::Warn },
                            ItProgressSegment { pct: 10.0, tone: ItTone::Danger },
                        ],
                    }
                    ItKeyValueStrip { items: kv_items }
                }
            }
        }
    }
}

/// Signal meters, avatars, and entity/participant chips (`Data & Media`).
#[component]
pub fn SignalEntitiesCard(controls: GalleryControls) -> Element {
    let mut meter_level = use_signal(|| 0.62_f64);
    let mut speaker_active = use_signal(|| true);

    rsx! {
        ItCard { heading: "ItLevelMeter, ItAvatar & ItChip".to_string(),
            div { class: "studio-stack-md",
                div { class: "studio-stack-sm",
                    ItLevelMeter {
                        level: *meter_level.read(),
                        threshold: 0.25,
                        size: ItLevelMeterSize::Lg,
                        aria_label: "Live signal level".to_string(),
                    }
                    div { class: "studio-gallery-row",
                        ItLevelMeter { level: 0.14, threshold: 0.25, state: ItLevelMeterState::Idle, size: ItLevelMeterSize::Sm, aria_label: "Idle signal level".to_string() }
                        ItLevelMeter { level: 0.56, threshold: 0.25, state: ItLevelMeterState::Active, size: ItLevelMeterSize::Md, aria_label: "Active signal level".to_string() }
                        ItLevelMeter { level: 0.84, threshold: 0.25, state: ItLevelMeterState::Warn, size: ItLevelMeterSize::Md, aria_label: "Warning signal level".to_string() }
                        ItLevelMeter { level: 0.96, threshold: 0.25, state: ItLevelMeterState::Hot, size: ItLevelMeterSize::Md, aria_label: "Hot signal level".to_string() }
                    }
                    ItSlider {
                        min: 0.0,
                        max: 1.0,
                        step: 0.02,
                        value: *meter_level.read(),
                        aria_label: "Adjust live signal level".to_string(),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(parsed) = evt.value().parse::<f64>() {
                                meter_level.set(parsed);
                            }
                        },
                    }
                }
                div { class: "studio-gallery-row",
                    ItAvatar { initials: "A1".to_string(), size: ItAvatarSize::Lg, signal_active: true, aria_label: "Speaking avatar".to_string() }
                    ItAvatar { initials: "M2".to_string(), size: ItAvatarSize::Md, muted: true, aria_label: "Muted avatar".to_string() }
                    ItAvatar { icon: IconId::HeadphonesOff, size: ItAvatarSize::Sm, deafened: true, aria_label: "Deafened avatar".to_string() }
                    ItChip {
                        label: "Speaker One".to_string(),
                        avatar: rsx! { ItAvatar { initials: "S1".to_string(), size: ItAvatarSize::Sm } },
                        trailing: rsx! { ItIcon { id: IconId::Mic, size: IconSize::Xs } },
                        signal_active: *speaker_active.read(),
                        interactive: true,
                        disabled: controls.disabled,
                        onclick: move |_| {
                            let next = !*speaker_active.read();
                            speaker_active.set(next);
                        },
                    }
                    ItChip { label: "Muted Peer".to_string(), leading_icon: IconId::MicOff, muted: true, disabled: controls.disabled }
                    ItChip { label: "Deafened Peer".to_string(), leading_icon: IconId::HeadphonesOff, deafened: true, disabled: controls.disabled }
                    ItBadge { tone: ItTone::Safe, signal_active: true, "Live Signal" }
                }
            }
        }
    }
}

/// Interactive `ItChartFrame`, `ItChartLegend`, and `ItChartYAxis` showcase (`Data & Media`).
#[component]
pub fn ComposableChartCard() -> Element {
    let mut mode = use_signal(|| "live".to_string());
    let mut visible = use_signal(|| vec![true, true, true]);
    let vis_snap = visible.read().clone();
    let mode_now = mode.read().clone();
    let entries = vec![
        ItChartLegendEntry::series("Primary", 1)
            .value("14.2ms")
            .active(vis_snap.first().copied().unwrap_or(true)),
        ItChartLegendEntry::series("Baseline", 2)
            .dashed(true)
            .value("18.0ms")
            .active(vis_snap.get(1).copied().unwrap_or(true)),
        ItChartLegendEntry::series("Target", 3)
            .value("12.0ms")
            .active(vis_snap.get(2).copied().unwrap_or(true)),
    ];

    rsx! {
        ItCard { heading: "ItChartFrame, ItChartLegend & ItChartYAxis".to_string(),
            ItChartFrame {
                title: "Service Latency".to_string(),
                subtitle: "Toggle legend chips or switch Live / Loading / Empty states.".to_string(),
                loading: mode_now == "loading",
                is_empty: mode_now == "empty",
                empty_message: "No telemetry window selected".to_string(),
                actions: rsx! {
                    ItSegmented {
                        size: ItButtonSize::Sm,
                        options: vec![
                            ItSegmentedOption::new("live", "Live"),
                            ItSegmentedOption::new("loading", "Loading"),
                            ItSegmentedOption::new("empty", "Empty"),
                        ],
                        value: mode_now,
                        aria_label: "Chart frame state".to_string(),
                        on_change: move |v| mode.set(v),
                    }
                },
                legend_slot: rsx! {
                    ItChartLegend {
                        items: entries,
                        compact: true,
                        on_toggle: move |idx: usize| {
                            let mut next = visible.write();
                            if let Some(flag) = next.get_mut(idx) {
                                *flag = !*flag;
                            }
                        },
                    }
                },
                yaxis: rsx! {
                    ItChartYAxis {
                        labels: vec!["60".to_string(), "30".to_string(), "0".to_string()],
                        align: ItTableAlign::Right,
                        compact: true,
                    }
                },
                hover_slot: rsx! {
                    div { class: "it-chart-hover-card",
                        span { "t=14:20" }
                        span { "p95 14.2ms" }
                    }
                },
                svg {
                    class: "it-chart-svg",
                    "data-it-chart": "true",
                    role: "img",
                    "aria-label": "Composable latency chart",
                    view_box: "0 0 300 72",
                    line { class: "it-chart-gridline is-major", x1: "0", y1: "16", x2: "300", y2: "16" }
                    line { class: "it-chart-gridline is-dashed", x1: "0", y1: "40", x2: "300", y2: "40" }
                    line { class: "it-chart-crosshair", x1: "150", y1: "0", x2: "150", y2: "72" }
                    if vis_snap.first().copied().unwrap_or(true) {
                        polygon {
                            class: "it-chart-area",
                            "data-it-series": "1",
                            points: "0,72 0,58 50,44 100,48 150,24 200,30 250,14 300,20 300,72",
                        }
                    }
                    for (idx, pts) in SERIES_POINTS.iter().enumerate() {
                        if vis_snap.get(idx).copied().unwrap_or(true) {
                            polyline {
                                key: "composable-s-{idx}",
                                class: if idx == 1 { "it-chart-line is-dashed" } else { "it-chart-line" },
                                "data-it-series": "{idx + 1}",
                                points: *pts,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Readiness checklist rows demonstrating all `ItStatusRowState` variants (`Data & Media`).
#[component]
pub fn StatusRowShowcaseCard(controls: GalleryControls) -> Element {
    rsx! {
        ItCard { heading: "ItStatusRow".to_string(),
            div { class: "studio-stack-sm",
                ItStatusRow {
                    label: "Runtime environment".to_string(),
                    state: ItStatusRowState::Ready,
                    detail: "Local toolchain verified".to_string(),
                    meta: "14ms".to_string(),
                }
                ItStatusRow {
                    label: "Artifact bundle".to_string(),
                    state: ItStatusRowState::Running,
                    detail: "Hashing deterministic outputs".to_string(),
                    meta: "64%".to_string(),
                    progress_pct: 64.0,
                }
                ItStatusRow {
                    label: "Contrast warning check".to_string(),
                    state: ItStatusRowState::Warn,
                    detail: "Review optional swatch override".to_string(),
                }
                ItStatusRow {
                    label: "Asset checksum".to_string(),
                    state: ItStatusRowState::Error,
                    error: "Simulated digest mismatch".to_string(),
                    actions: rsx! {
                        ItButton {
                            size: ItButtonSize::Sm,
                            variant: ItButtonVariant::Ghost,
                            disabled: controls.disabled,
                            "Retry"
                        }
                    },
                }
                ItStatusRow {
                    label: "Optional telemetry".to_string(),
                    state: ItStatusRowState::Skipped,
                    compact: true,
                }
            }
        }
    }
}

/// Safe Dioxus RSX Markdown view specimen (`Data & Media`).
#[component]
pub fn MarkdownShowcaseCard() -> Element {
    let mut copy_status = use_signal(|| Option::<String>::None);

    rsx! {
        ItCard {
            heading: "ItMarkdownView".to_string(),
            actions: rsx! {
                if let Some(ref status) = *copy_status.read() {
                    ItBadge { tone: ItTone::Safe, leading_icon: IconId::Check, "{status}" }
                }
            },
            ItMarkdownView {
                content: SAMPLE_MARKDOWN.to_string(),
                on_copy_code: move |code: String| {
                    let label = match copy_text_to_clipboard(&code) {
                        ClipboardResult::Copied => "Copied snippet",
                        ClipboardResult::FallbackInline => "Copy requested",
                    };
                    copy_status.set(Some(label.to_string()));
                },
            }
        }
    }
}

fn kv(key: &str, value: &str, numeric: bool) -> ItKeyValueItem {
    ItKeyValueItem {
        key: key.into(),
        value: value.into(),
        numeric,
    }
}
