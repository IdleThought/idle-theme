//! Category C (Part 1) — Buttons, icon buttons, button group, and re-exported controls.

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::icon::ItIcon;
use crate::overlay_portal::ItOverlayContext;
use crate::overlays::{ItTooltip, ItTooltipPlacement};
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{bool_attr, join_classes};

pub use crate::controls_choices::{ItCheckbox, ItRadioCard, ItRadioGroup, ItSwitch};
#[expect(deprecated, reason = "Keep deprecated alias through 0.3.x")]
pub use crate::controls_segmented::ItSegmentOption;
pub use crate::controls_segmented::{ItSegmented, ItSegmentedOption, next_enabled_segment_value};
pub use crate::theme_toggle::{
    ItThemeToggle, theme_toggle_icon, theme_toggle_label, toggled_theme_kind,
};

/// Canonical `.it-btn` visual variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItButtonVariant {
    #[default]
    Default,
    Primary,
    Danger,
    Warn,
    Safe,
    Ghost,
}

impl ItButtonVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Primary => "is-primary",
            Self::Danger => "is-danger",
            Self::Warn => "is-warn",
            Self::Safe => "is-safe",
            Self::Ghost => "is-ghost",
        }
    }
}

/// Canonical button size tokens aligned with density control heights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItButtonSize {
    #[default]
    Default,
    Sm,
}

impl ItButtonSize {
    pub(crate) const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Sm => "is-sm",
        }
    }

    pub(crate) const fn icon_size(self) -> IconSize {
        match self {
            Self::Default => IconSize::Sm,
            Self::Sm => IconSize::Xs,
        }
    }
}

/// HTML button `type` attribute (defaults to `"button"` for non-submit safety).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItButtonType {
    #[default]
    Button,
    Submit,
    Reset,
}

impl ItButtonType {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Submit => "submit",
            Self::Reset => "reset",
        }
    }
}

/// Canonical `.it-icon-btn` visual variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItIconButtonVariant {
    #[default]
    Default,
    Ghost,
    Danger,
}

impl ItIconButtonVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Ghost => "is-ghost",
            Self::Danger => "is-danger",
        }
    }
}

/// Canonical `.it-btn` control enforcing design-system variants, sizes, and `IconId` slots.
#[component]
pub fn ItButton(
    #[props(default)] variant: ItButtonVariant,
    #[props(default)] size: ItButtonSize,
    #[props(default)] button_type: ItButtonType,
    #[props(optional)] leading_icon: Option<IconId>,
    #[props(optional)] trailing_icon: Option<IconId>,
    #[props(default)] active: bool,
    #[props(default)] loading: bool,
    #[props(default)] disabled: bool,
    #[props(optional)] pressed: Option<bool>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)] on_mount: Option<EventHandler<MountedEvent>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let overlay_ctx = try_use_context::<ItOverlayContext>();
    let mut btn_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let is_disabled = disabled || loading;
    let active_cls = if active { "is-active" } else { "" };
    let loading_cls = if loading { "is-loading" } else { "" };
    let classes = join_classes(
        &[
            "it-btn",
            variant.class_name(),
            size.class_name(),
            active_cls,
            loading_cls,
        ],
        class.as_deref(),
    );
    let icon_size = size.icon_size();

    let btn = rsx! {
        button {
            r#type: button_type.as_str(),
            class: "{classes}",
            // Keep loading buttons focusable via aria-disabled/aria-busy (WCAG focus continuity).
            disabled: disabled,
            aria_disabled: is_disabled.then_some("true"),
            aria_busy: loading.then_some("true"),
            aria_pressed: pressed.map(bool_attr),
            onmounted: move |evt| {
                btn_el.set(Some(evt.data()));
                if let Some(handler) = &on_mount {
                    handler.call(evt);
                }
            },
            onclick: move |evt| {
                if let (Some(mut ctx), Some(el)) = (overlay_ctx, btn_el.try_peek().ok().and_then(|g| g.clone())) {
                    ctx.record_focus_el(el);
                }
                if !is_disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            if loading {
                ItSpinner { size: ItSpinnerSize::Sm, decorative: true }
            } else if let Some(icon_id) = leading_icon {
                ItIcon { id: icon_id, size: icon_size }
            }
            {children}
            if let Some(icon_id) = trailing_icon {
                ItIcon { id: icon_id, size: icon_size }
            }
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, tooltip_multiline, false, btn)
}

/// Square `1:1` icon-only button requiring a non-optional `aria_label` (zero HTML `title`).
///
/// Automatically renders a canonical [`ItTooltip`] defaulting to `aria_label` unless
/// `show_tooltip` is `false`.
#[component]
pub fn ItIconButton(
    /// Canonical glyph identifier.
    icon: IconId,
    /// Required accessible label enforced at compile time.
    #[props(into)]
    aria_label: String,
    #[props(default)] variant: ItIconButtonVariant,
    #[props(default)] size: ItButtonSize,
    #[props(default)] active: bool,
    #[props(default)] disabled: bool,
    #[props(optional)] pressed: Option<bool>,
    #[props(optional)] expanded: Option<bool>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default = true)] show_tooltip: bool,
    #[props(default)] tooltip_open: bool,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)] on_mount: Option<EventHandler<MountedEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let overlay_ctx = try_use_context::<ItOverlayContext>();
    let mut btn_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let active_cls = if active { "is-active" } else { "" };
    let classes = join_classes(
        &[
            "it-icon-btn",
            variant.class_name(),
            size.class_name(),
            active_cls,
        ],
        class.as_deref(),
    );
    let resolved_tip = show_tooltip
        .then(|| tooltip.unwrap_or_else(|| aria_label.clone()))
        .filter(|s| !s.trim().is_empty());
    let btn = rsx! {
        button {
            r#type: "button",
            class: "{classes}",
            aria_label: "{aria_label}",
            disabled: disabled,
            aria_disabled: disabled.then_some("true"),
            aria_pressed: pressed.map(bool_attr),
            aria_expanded: expanded.map(bool_attr),
            onmounted: move |evt| {
                btn_el.set(Some(evt.data()));
                if let Some(handler) = &on_mount {
                    handler.call(evt);
                }
            },
            onclick: move |evt| {
                if let (Some(mut ctx), Some(el)) = (overlay_ctx, btn_el.try_peek().ok().and_then(|g| g.clone())) {
                    ctx.record_focus_el(el);
                }
                if !disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            ItIcon { id: icon, size: size.icon_size() }
        }
    };

    if let Some(tip) = resolved_tip {
        rsx! {
            ItTooltip {
                content: tip,
                open: tooltip_open,
                placement: tooltip_placement,
                multiline: tooltip_multiline,
                {btn}
            }
        }
    } else {
        btn
    }
}

/// Horizontal button group container with consistent tokenized spacing.
#[component]
pub fn ItButtonGroup(
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-btn-group"], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            role: "group",
            aria_label: aria_label,
            {children}
        }
    }
}
