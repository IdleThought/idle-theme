//! Compact delivery receipt and status pill primitive (`ItDeliveryReceipt`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::ItTone;
use crate::icon::ItIcon;
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::join_classes;

/// Lightweight compact status pill or delivery receipt displaying an optional icon, label,
/// secondary detail, and tabular count (e.g., `"Sent to Reasoning Model"`, `"5/10 media"`).
#[component]
pub fn ItDeliveryReceipt(
    #[props(into)] label: String,
    #[props(optional, into)] detail: Option<String>,
    #[props(optional, into)] count: Option<String>,
    #[props(optional)] icon: Option<IconId>,
    #[props(default)] tone: ItTone,
    #[props(default = true)] pill: bool,
    #[props(default)] live: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &[
            "it-delivery-receipt",
            tone.badge_class(),
            if pill { "is-pill" } else { "" },
        ],
        class.as_deref(),
    );
    let clean_detail = detail.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let clean_count = count.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let receipt = rsx! {
        span {
            class: "{classes}",
            role: live.then_some("status"),
            aria_live: live.then_some("polite"),
            if let Some(icon_id) = icon {
                ItIcon { id: icon_id, size: IconSize::Xs }
            }
            span { class: "it-delivery-receipt-label", "{label}" }
            if let Some(d) = clean_detail {
                span { class: "it-delivery-receipt-sep", aria_hidden: "true", "\u{00B7}" }
                span { class: "it-delivery-receipt-detail it-num", "{d}" }
            }
            if let Some(c) = clean_count {
                span { class: "it-delivery-receipt-sep", aria_hidden: "true", "\u{00B7}" }
                span { class: "it-delivery-receipt-count it-num", "{c}" }
            }
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, false, false, receipt)
}
