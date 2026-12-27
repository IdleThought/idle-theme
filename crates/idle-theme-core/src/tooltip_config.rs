//! Centralized tooltip behavior, timing, and sizing configuration shared across consumers.

use serde::{Deserialize, Serialize};

/// Default maximum width in logical pixels for single-line tooltips.
pub const DEFAULT_TOOLTIP_MAX_WIDTH_PX: u16 = 320;
/// Default maximum width in logical pixels for multiline tooltips.
pub const DEFAULT_TOOLTIP_MULTILINE_MAX_WIDTH_PX: u16 = 460;
/// Minimum allowed maximum width in logical pixels for any tooltip.
pub const MIN_TOOLTIP_MAX_WIDTH_PX: u16 = 160;
/// Maximum allowed maximum width in logical pixels for any tooltip.
pub const MAX_TOOLTIP_MAX_WIDTH_PX: u16 = 720;

const fn default_enabled() -> bool {
    true
}

const fn default_max_width_px() -> u16 {
    DEFAULT_TOOLTIP_MAX_WIDTH_PX
}

const fn default_multiline_max_width_px() -> u16 {
    DEFAULT_TOOLTIP_MULTILINE_MAX_WIDTH_PX
}

const fn clamp_tooltip_width(px: u16) -> u16 {
    if px < MIN_TOOLTIP_MAX_WIDTH_PX {
        MIN_TOOLTIP_MAX_WIDTH_PX
    } else if px > MAX_TOOLTIP_MAX_WIDTH_PX {
        MAX_TOOLTIP_MAX_WIDTH_PX
    } else {
        px
    }
}

/// Centralized tooltip policy controlling enablement, delays, lifetime, and max widths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct ItTooltipConfig {
    /// Master switch enabling or suppressing all `idle-theme` tooltips.
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Delay in milliseconds before showing a tooltip on hover or focus (`0` = immediate).
    pub show_delay_ms: u32,
    /// Delay in milliseconds before hiding a tooltip on mouse leave or blur (`0` = immediate).
    pub hide_delay_ms: u32,
    /// Optional automatic dismissal lifetime in milliseconds (`None` = stay open while hovered).
    pub auto_hide_ms: Option<u32>,
    /// Maximum width in logical pixels for standard tooltips (`160..=720`).
    #[serde(default = "default_max_width_px")]
    pub max_width_px: u16,
    /// Maximum width in logical pixels for multiline tooltips (`160..=720`).
    #[serde(default = "default_multiline_max_width_px")]
    pub multiline_max_width_px: u16,
}

impl Default for ItTooltipConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_delay_ms: 0,
            hide_delay_ms: 0,
            auto_hide_ms: None,
            max_width_px: DEFAULT_TOOLTIP_MAX_WIDTH_PX,
            multiline_max_width_px: DEFAULT_TOOLTIP_MULTILINE_MAX_WIDTH_PX,
        }
    }
}

impl ItTooltipConfig {
    /// Returns `max_width_px` clamped into `MIN_TOOLTIP_MAX_WIDTH_PX..=MAX_TOOLTIP_MAX_WIDTH_PX`.
    #[must_use]
    pub const fn effective_max_width_px(&self) -> u16 {
        clamp_tooltip_width(self.max_width_px)
    }

    /// Returns `multiline_max_width_px` clamped into `MIN_TOOLTIP_MAX_WIDTH_PX..=MAX_TOOLTIP_MAX_WIDTH_PX`.
    #[must_use]
    pub const fn effective_multiline_max_width_px(&self) -> u16 {
        clamp_tooltip_width(self.multiline_max_width_px)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_enabled_immediate_and_bounded() {
        let cfg = ItTooltipConfig::default();
        assert!(cfg.enabled);
        assert_eq!(cfg.show_delay_ms, 0);
        assert_eq!(cfg.hide_delay_ms, 0);
        assert_eq!(cfg.auto_hide_ms, None);
        assert_eq!(cfg.max_width_px, DEFAULT_TOOLTIP_MAX_WIDTH_PX);
        assert_eq!(
            cfg.multiline_max_width_px,
            DEFAULT_TOOLTIP_MULTILINE_MAX_WIDTH_PX
        );
        assert_eq!(cfg.effective_max_width_px(), 320);
        assert_eq!(cfg.effective_multiline_max_width_px(), 460);
    }

    #[test]
    fn width_clamping_respects_bounds() {
        let low = ItTooltipConfig {
            max_width_px: 40,
            multiline_max_width_px: 10,
            ..Default::default()
        };
        assert_eq!(low.effective_max_width_px(), MIN_TOOLTIP_MAX_WIDTH_PX);
        assert_eq!(
            low.effective_multiline_max_width_px(),
            MIN_TOOLTIP_MAX_WIDTH_PX
        );

        let high = ItTooltipConfig {
            max_width_px: 1200,
            multiline_max_width_px: 2000,
            ..Default::default()
        };
        assert_eq!(high.effective_max_width_px(), MAX_TOOLTIP_MAX_WIDTH_PX);
        assert_eq!(
            high.effective_multiline_max_width_px(),
            MAX_TOOLTIP_MAX_WIDTH_PX
        );
    }

    #[cfg(feature = "json")]
    #[test]
    fn serde_round_trip_and_defaults() {
        let custom = ItTooltipConfig {
            enabled: false,
            show_delay_ms: 250,
            hide_delay_ms: 100,
            auto_hide_ms: Some(5000),
            max_width_px: 380,
            multiline_max_width_px: 520,
        };
        let json = serde_json::to_string(&custom).expect("serialize tooltip config");
        let parsed: ItTooltipConfig = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, custom);

        let empty: ItTooltipConfig = serde_json::from_str("{}").expect("default deserialize");
        assert_eq!(empty, ItTooltipConfig::default());
    }
}
