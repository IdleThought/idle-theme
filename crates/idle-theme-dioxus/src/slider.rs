//! Range slider primitive (`ItSlider`) with optional detent reference tick.

use dioxus::prelude::*;

use crate::forms::ItFieldContext;
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{fmt_pct, join_classes};

/// Formats the filled-track percentage for [`ItSlider`] clamped to `0..=100`.
#[must_use]
pub fn slider_fill_pct(value: f64, min: f64, max: f64) -> String {
    let span = max - min;
    if !span.is_finite() || span <= 0.0 || !value.is_finite() {
        return "0".to_string();
    }
    fmt_pct((value - min) / span * 100.0)
}

fn fill_pct_num(value: f64, min: f64, max: f64) -> f64 {
    let span = max - min;
    if !span.is_finite() || span <= 0.0 || !value.is_finite() {
        return 0.0;
    }
    ((value - min) / span * 100.0).clamp(0.0, 100.0)
}

/// Canonical styled `<input type="range">` slider with optional detent tick and readout.
#[component]
pub fn ItSlider(
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default = 50.0)] value: f64,
    #[props(optional)] detent_pct: Option<f64>,
    #[props(optional, into)] unit_label: Option<String>,
    #[props(optional, into)] id: Option<String>,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] aria_valuetext: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let field_ctx = try_use_context::<ItFieldContext>();
    let resolved_id = id.or_else(|| field_ctx.as_ref().map(|c| c.control_id.clone()));
    let described_by = field_ctx.as_ref().and_then(|c| c.described_by.clone());
    let classes = join_classes(&["it-slider"], class.as_deref());
    let min_s = min.to_string();
    let max_s = max.to_string();
    let step_s = step.to_string();
    let val_s = value.to_string();
    let pct_num = fill_pct_num(value, min, max);
    let pct_s = slider_fill_pct(value, min, max);
    let track_style = format!("--it-slider-pct: {pct_s}%;");
    let unit = unit_label.unwrap_or_default();
    let resolved_valuetext = aria_valuetext.unwrap_or_else(|| format!("{val_s}{unit}"));

    let input_el = rsx! {
        input {
            r#type: "range",
            id: resolved_id,
            class: "{classes}",
            style: "{track_style}",
            min: "{min_s}",
            max: "{max_s}",
            step: "{step_s}",
            value: "{val_s}",
            aria_label: aria_label,
            aria_describedby: described_by,
            aria_valuemin: "{min_s}",
            aria_valuemax: "{max_s}",
            aria_valuenow: "{val_s}",
            aria_valuetext: "{resolved_valuetext}",
            disabled: disabled,
            oninput: move |evt| {
                if let Some(handler) = &oninput {
                    handler.call(evt);
                }
            },
        }
    };

    let row = rsx! {
        div { class: "it-slider-row",
            if let Some(raw_detent) = detent_pct {
                {
                    let clamped = if raw_detent.is_finite() {
                        raw_detent.clamp(0.0, 100.0)
                    } else {
                        0.0
                    };
                    let detent_s = fmt_pct(clamped);
                    let at_detent = (pct_num - clamped).abs() <= 0.5;
                    let detent_cls = if at_detent {
                        "it-slider-detent is-at-detent"
                    } else {
                        "it-slider-detent"
                    };
                    let detent_style = format!("--it-slider-detent-pct: {detent_s}%;");
                    rsx! {
                        div { class: "it-slider-track-wrap",
                            span {
                                class: "{detent_cls}",
                                style: "{detent_style}",
                                aria_hidden: "true",
                            }
                            {input_el}
                        }
                    }
                }
            } else {
                {input_el}
            }
            if !unit.is_empty() {
                span { class: "it-num", "{val_s}{unit}" }
            }
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, tooltip_multiline, true, row)
}
