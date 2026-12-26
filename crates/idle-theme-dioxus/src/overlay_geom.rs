//! Pure viewport-clamped positioning math for tooltips, InfoTips, and popovers.

/// Preferred placement direction for [`ItTooltip`], [`ItInfoTip`], and [`ItPopover`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItTooltipPlacement {
    #[default]
    Auto,
    Top,
    Bottom,
    Left,
    Right,
}

impl ItTooltipPlacement {
    /// Returns the `data-it-placement` attribute value for CSS fallback positioning.
    pub(crate) const fn data_attr(self) -> Option<&'static str> {
        match self {
            Self::Bottom => Some("bottom"),
            Self::Left => Some("left"),
            Self::Right => Some("right"),
            Self::Auto | Self::Top => None,
        }
    }
}

/// Element rectangle relative to the overlay layer origin (in CSS pixels).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ViewportRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Computed fixed-layer coordinates expressed as viewport percentages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct OverlayPosition {
    pub left_pct: f64,
    pub top_pct: f64,
}

const GAP: f64 = 6.0;
const MARGIN: f64 = 8.0;

/// Computes viewport-clamped overlay coordinates in percentages (zero `px` inline styles).
pub(crate) fn compute_overlay_position(
    trigger: ViewportRect,
    overlay_size: (f64, f64),
    viewport: (f64, f64),
    placement: ItTooltipPlacement,
    prefer_below_when_auto: bool,
) -> Option<OverlayPosition> {
    let (vw, vh) = viewport;
    if !vw.is_finite() || !vh.is_finite() || vw <= 1.0 || vh <= 1.0 {
        return None;
    }
    if !trigger.x.is_finite()
        || !trigger.y.is_finite()
        || !trigger.width.is_finite()
        || !trigger.height.is_finite()
    {
        return None;
    }

    let ow = if overlay_size.0.is_finite() {
        overlay_size.0.max(0.0)
    } else {
        0.0
    };
    let oh = if overlay_size.1.is_finite() {
        overlay_size.1.max(0.0)
    } else {
        0.0
    };

    let max_x = (vw - ow - MARGIN).max(MARGIN);
    let max_y = (vh - oh - MARGIN).max(MARGIN);

    let (x, y) = match placement {
        ItTooltipPlacement::Left | ItTooltipPlacement::Right => {
            let left_x = trigger.x - ow - GAP;
            let right_x = trigger.x + trigger.width + GAP;
            let left_fits = left_x >= MARGIN;
            let right_fits = right_x + ow <= vw - MARGIN;
            let chosen_x = if matches!(placement, ItTooltipPlacement::Left) {
                if left_fits {
                    left_x
                } else if right_fits {
                    right_x
                } else {
                    left_x
                }
            } else if right_fits {
                right_x
            } else if left_fits {
                left_x
            } else {
                right_x
            };
            let ideal_y = trigger.y + (trigger.height - oh) * 0.5;
            (chosen_x.clamp(MARGIN, max_x), ideal_y.clamp(MARGIN, max_y))
        }
        ItTooltipPlacement::Top | ItTooltipPlacement::Bottom | ItTooltipPlacement::Auto => {
            let top_y = trigger.y - oh - GAP;
            let bot_y = trigger.y + trigger.height + GAP;
            let top_fits = top_y >= MARGIN;
            let bot_fits = bot_y + oh <= vh - MARGIN;
            let chosen_y = choose_vertical_y(
                trigger,
                top_y,
                bot_y,
                top_fits,
                bot_fits,
                vh,
                placement,
                prefer_below_when_auto,
            );
            let ideal_x = trigger.x + (trigger.width - ow) * 0.5;
            (ideal_x.clamp(MARGIN, max_x), chosen_y.clamp(MARGIN, max_y))
        }
    };

    Some(OverlayPosition {
        left_pct: (x / vw * 100.0).clamp(0.0, 100.0),
        top_pct: (y / vh * 100.0).clamp(0.0, 100.0),
    })
}

#[allow(clippy::too_many_arguments)]
fn choose_vertical_y(
    trigger: ViewportRect,
    top_y: f64,
    bot_y: f64,
    top_fits: bool,
    bot_fits: bool,
    vh: f64,
    placement: ItTooltipPlacement,
    prefer_below_when_auto: bool,
) -> f64 {
    let want_below = match placement {
        ItTooltipPlacement::Top => false,
        ItTooltipPlacement::Bottom => true,
        ItTooltipPlacement::Auto => prefer_below_when_auto,
        ItTooltipPlacement::Left | ItTooltipPlacement::Right => false,
    };
    if want_below {
        if bot_fits {
            bot_y
        } else if top_fits || trigger.y > vh - (trigger.y + trigger.height) {
            top_y
        } else {
            bot_y
        }
    } else if top_fits {
        top_y
    } else if bot_fits || vh - (trigger.y + trigger.height) > trigger.y {
        bot_y
    } else {
        top_y
    }
}

/// Formats [`OverlayPosition`] as an inline percentage style (`left: X%; top: Y%;`).
pub(crate) fn format_position_style(pos: OverlayPosition) -> String {
    let left = trim_pct(pos.left_pct);
    let top = trim_pct(pos.top_pct);
    format!("left: {left}%; top: {top}%;")
}

fn trim_pct(value: f64) -> String {
    let clamped = if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    };
    let mut s = format!("{clamped:.3}");
    while s.ends_with('0') && s.contains('.') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" { "0".to_string() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, width: f64, height: f64) -> ViewportRect {
        ViewportRect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn centers_above_trigger_when_space_available() {
        let pos = compute_overlay_position(
            rect(400.0, 300.0, 100.0, 34.0),
            (120.0, 28.0),
            (1000.0, 800.0),
            ItTooltipPlacement::Auto,
            false,
        );
        assert!(pos.is_some());
        if let Some(pos) = pos {
            assert!((pos.left_pct - 39.0).abs() < 0.01);
            assert!((pos.top_pct - 33.25).abs() < 0.01);
            assert!(!format_position_style(pos).contains("px"));
        }
    }

    #[test]
    fn flips_below_when_near_top_edge() {
        let pos = compute_overlay_position(
            rect(500.0, 12.0, 34.0, 34.0),
            (160.0, 28.0),
            (1000.0, 800.0),
            ItTooltipPlacement::Auto,
            false,
        );
        assert!(pos.is_some());
        if let Some(pos) = pos {
            assert!((pos.top_pct - 6.5).abs() < 0.01);
        }
    }

    #[test]
    fn clamps_right_and_left_viewport_edges() {
        let rp = compute_overlay_position(
            rect(960.0, 10.0, 30.0, 34.0),
            (180.0, 28.0),
            (1000.0, 800.0),
            ItTooltipPlacement::Auto,
            false,
        );
        assert!(rp.is_some());
        if let Some(rp) = rp {
            assert!((rp.left_pct - 81.2).abs() < 0.01);
        }

        let lp = compute_overlay_position(
            rect(4.0, 200.0, 28.0, 28.0),
            (140.0, 28.0),
            (1000.0, 800.0),
            ItTooltipPlacement::Auto,
            false,
        );
        assert!(lp.is_some());
        if let Some(lp) = lp {
            assert!((lp.left_pct - 0.8).abs() < 0.01);
        }
    }

    #[test]
    fn infotip_prefers_below_and_flips_above_at_bottom_edge() {
        let mid = compute_overlay_position(
            rect(200.0, 200.0, 28.0, 28.0),
            (220.0, 80.0),
            (1000.0, 800.0),
            ItTooltipPlacement::Auto,
            true,
        );
        assert!(mid.is_some());
        if let Some(mid) = mid {
            assert!((mid.top_pct - 29.25).abs() < 0.01);
        }

        let bot = compute_overlay_position(
            rect(200.0, 750.0, 28.0, 28.0),
            (220.0, 80.0),
            (1000.0, 800.0),
            ItTooltipPlacement::Auto,
            true,
        );
        assert!(bot.is_some());
        if let Some(bot) = bot {
            assert!((bot.top_pct - 83.0).abs() < 0.01);
        }
    }

    #[test]
    fn left_and_right_placements_flip_when_clipped() {
        let flipped_right = compute_overlay_position(
            rect(10.0, 300.0, 30.0, 30.0),
            (120.0, 30.0),
            (1000.0, 800.0),
            ItTooltipPlacement::Left,
            false,
        );
        assert!(flipped_right.is_some());
        if let Some(p) = flipped_right {
            assert!((p.left_pct - 4.6).abs() < 0.01);
        }

        let flipped_left = compute_overlay_position(
            rect(960.0, 300.0, 30.0, 30.0),
            (120.0, 30.0),
            (1000.0, 800.0),
            ItTooltipPlacement::Right,
            false,
        );
        assert!(flipped_left.is_some());
        if let Some(p) = flipped_left {
            assert!((p.left_pct - 83.4).abs() < 0.01);
        }
    }

    #[test]
    fn returns_none_for_invalid_viewport() {
        let trigger = rect(10.0, 10.0, 20.0, 20.0);
        assert!(
            compute_overlay_position(
                trigger,
                (100.0, 20.0),
                (0.0, 600.0),
                ItTooltipPlacement::Auto,
                false
            )
            .is_none()
        );
        assert!(
            compute_overlay_position(
                trigger,
                (100.0, 20.0),
                (f64::NAN, 600.0),
                ItTooltipPlacement::Auto,
                false
            )
            .is_none()
        );
    }
}
