//! Pure viewport- and bounds-clamped positioning math for tooltips, InfoTips, and popovers.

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
pub struct ViewportRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Computed fixed-layer coordinates expressed as viewport percentages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayPosition {
    pub left_pct: f64,
    pub top_pct: f64,
    pub max_width_pct: Option<f64>,
    pub max_height_pct: Option<f64>,
}

const GAP: f64 = 6.0;
const MARGIN: f64 = 8.0;

fn intersect_with_viewport(bounds: ViewportRect, vw: f64, vh: f64) -> Option<ViewportRect> {
    if !bounds.x.is_finite()
        || !bounds.y.is_finite()
        || !bounds.width.is_finite()
        || !bounds.height.is_finite()
    {
        return None;
    }
    let left = bounds.x.max(0.0);
    let top = bounds.y.max(0.0);
    let right = (bounds.x + bounds.width).min(vw);
    let bottom = (bounds.y + bounds.height).min(vh);
    if right - left <= 1.0 || bottom - top <= 1.0 {
        None
    } else {
        Some(ViewportRect {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        })
    }
}

/// Computes overlay coordinates clamped inside optional `bounds` intersected with `viewport`.
#[must_use]
pub fn compute_overlay_position_in_bounds(
    trigger: ViewportRect,
    overlay_size: (f64, f64),
    viewport: (f64, f64),
    bounds: Option<ViewportRect>,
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

    let box_rect = bounds
        .and_then(|b| intersect_with_viewport(b, vw, vh))
        .unwrap_or(ViewportRect {
            x: 0.0,
            y: 0.0,
            width: vw,
            height: vh,
        });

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

    let mx = ((box_rect.width - ow) * 0.5).clamp(0.0, MARGIN);
    let my = ((box_rect.height - oh) * 0.5).clamp(0.0, MARGIN);
    let min_x = box_rect.x + mx;
    let min_y = box_rect.y + my;
    let max_x = (box_rect.x + box_rect.width - ow - mx).max(min_x);
    let max_y = (box_rect.y + box_rect.height - oh - my).max(min_y);

    let left_x = trigger.x - ow - GAP;
    let right_x = trigger.x + trigger.width + GAP;
    let top_y = trigger.y - oh - GAP;
    let bot_y = trigger.y + trigger.height + GAP;
    let left_fits = left_x >= min_x && left_x <= max_x;
    let right_fits = right_x >= min_x && right_x <= max_x;
    let top_fits = top_y >= min_y && top_y <= max_y;
    let bot_fits = bot_y >= min_y && bot_y <= max_y;
    let center_x = trigger.x + (trigger.width - ow) * 0.5;
    let center_y = trigger.y + (trigger.height - oh) * 0.5;

    let (x, y) = match placement {
        ItTooltipPlacement::Left | ItTooltipPlacement::Right => {
            let prefer_left = matches!(placement, ItTooltipPlacement::Left);
            if prefer_left && (left_fits || right_fits) {
                let cx = if left_fits { left_x } else { right_x };
                (cx.clamp(min_x, max_x), center_y.clamp(min_y, max_y))
            } else if !prefer_left && (right_fits || left_fits) {
                let cx = if right_fits { right_x } else { left_x };
                (cx.clamp(min_x, max_x), center_y.clamp(min_y, max_y))
            } else if bot_fits || top_fits {
                let cy = if bot_fits { bot_y } else { top_y };
                (center_x.clamp(min_x, max_x), cy.clamp(min_y, max_y))
            } else {
                let cx = if prefer_left { left_x } else { right_x };
                (cx.clamp(min_x, max_x), center_y.clamp(min_y, max_y))
            }
        }
        ItTooltipPlacement::Top | ItTooltipPlacement::Bottom | ItTooltipPlacement::Auto => {
            let want_below = match placement {
                ItTooltipPlacement::Top => false,
                ItTooltipPlacement::Bottom => true,
                ItTooltipPlacement::Auto => prefer_below_when_auto,
                ItTooltipPlacement::Left | ItTooltipPlacement::Right => false,
            };
            let vertical_y = if want_below {
                bot_fits
                    .then_some(bot_y)
                    .or_else(|| top_fits.then_some(top_y))
            } else {
                top_fits
                    .then_some(top_y)
                    .or_else(|| bot_fits.then_some(bot_y))
            };
            if let Some(vy) = vertical_y {
                (center_x.clamp(min_x, max_x), vy)
            } else if right_fits || left_fits {
                let cx = if right_fits { right_x } else { left_x };
                (cx.clamp(min_x, max_x), center_y.clamp(min_y, max_y))
            } else {
                let space_above = trigger.y - box_rect.y;
                let space_below = box_rect.y + box_rect.height - (trigger.y + trigger.height);
                let cy = if want_below {
                    if space_below >= space_above {
                        bot_y
                    } else {
                        top_y
                    }
                } else if space_above >= space_below {
                    top_y
                } else {
                    bot_y
                };
                (center_x.clamp(min_x, max_x), cy.clamp(min_y, max_y))
            }
        }
    };

    let (max_width_pct, max_height_pct) = compute_bounds_max_pcts(viewport, bounds);

    Some(OverlayPosition {
        left_pct: (x / vw * 100.0).clamp(0.0, 100.0),
        top_pct: (y / vh * 100.0).clamp(0.0, 100.0),
        max_width_pct,
        max_height_pct,
    })
}

fn compute_bounds_max_pcts(
    viewport: (f64, f64),
    bounds: Option<ViewportRect>,
) -> (Option<f64>, Option<f64>) {
    let (vw, vh) = viewport;
    if !vw.is_finite() || !vh.is_finite() || vw <= 1.0 || vh <= 1.0 {
        return (None, None);
    }
    let Some(box_rect) = bounds.and_then(|b| intersect_with_viewport(b, vw, vh)) else {
        return (None, None);
    };
    let avail_w = (box_rect.width - 2.0 * MARGIN).max(0.0);
    let avail_h = (box_rect.height - 2.0 * MARGIN).max(0.0);
    let max_width_pct =
        (avail_w < vw - 2.0 * MARGIN - 0.5).then(|| (avail_w / vw * 100.0).clamp(0.0, 100.0));
    let max_height_pct =
        (avail_h < vh - 2.0 * MARGIN - 0.5).then(|| (avail_h / vh * 100.0).clamp(0.0, 100.0));
    (max_width_pct, max_height_pct)
}

/// Formats pre-measurement inline style preserving bounds constraints before `get_client_rect()`.
pub(crate) fn format_initial_portal_style(
    viewport: (f64, f64),
    bounds: Option<ViewportRect>,
) -> String {
    let (max_width_pct, max_height_pct) = compute_bounds_max_pcts(viewport, bounds);
    let mut out = String::from("left: 0%; top: 0%;");
    if let Some(mw) = max_width_pct {
        out.push_str(&format!(" --it-overlay-max-w: {}%;", trim_pct(mw)));
    }
    if let Some(mh) = max_height_pct {
        out.push_str(&format!(" --it-overlay-max-h: {}%;", trim_pct(mh)));
    }
    out
}

/// Formats [`OverlayPosition`] as inline percentage CSS (`left: X%; top: Y%;` + optional bounds vars).
pub(crate) fn format_position_style(pos: OverlayPosition) -> String {
    let left = trim_pct(pos.left_pct);
    let top = trim_pct(pos.top_pct);
    let mut out = format!("left: {left}%; top: {top}%;");
    if let Some(mw) = pos.max_width_pct {
        out.push_str(&format!(" --it-overlay-max-w: {}%;", trim_pct(mw)));
    }
    if let Some(mh) = pos.max_height_pct {
        out.push_str(&format!(" --it-overlay-max-h: {}%;", trim_pct(mh)));
    }
    out
}

pub(crate) const MENU_MARGIN: f64 = 8.0;

/// Computes viewport-clamped context menu coordinates in percentages (`0..=100`, zero `px`).
///
/// Flips the menu left/up when opening from `(anchor_x_pct, anchor_y_pct)` would clip the
/// right or bottom viewport edge, then clamps strictly inside [`MENU_MARGIN`] of each edge.
#[must_use]
pub fn compute_context_menu_position(
    anchor_x_pct: f32,
    anchor_y_pct: f32,
    menu_size: (f64, f64),
    viewport: (f64, f64),
) -> Option<(f64, f64)> {
    compute_context_menu_position_in_bounds(anchor_x_pct, anchor_y_pct, menu_size, viewport, None)
}

/// Computes context menu coordinates clamped inside optional `(left, top, width, height)` bounds.
#[must_use]
pub fn compute_context_menu_position_in_bounds(
    anchor_x_pct: f32,
    anchor_y_pct: f32,
    menu_size: (f64, f64),
    viewport: (f64, f64),
    bounds: Option<(f64, f64, f64, f64)>,
) -> Option<(f64, f64)> {
    let (vw, vh) = viewport;
    if !vw.is_finite() || !vh.is_finite() || vw <= 1.0 || vh <= 1.0 {
        return None;
    }
    let (bx, by, bw, bh) = bounds
        .and_then(|(x, y, w, h)| {
            if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() {
                return None;
            }
            let left = x.max(0.0);
            let top = y.max(0.0);
            let right = (x + w).min(vw);
            let bottom = (y + h).min(vh);
            (right - left > 1.0 && bottom - top > 1.0).then_some((
                left,
                top,
                right - left,
                bottom - top,
            ))
        })
        .unwrap_or((0.0, 0.0, vw, vh));
    let ax = (clamp_pct_f64(f64::from(anchor_x_pct)) / 100.0) * vw;
    let ay = (clamp_pct_f64(f64::from(anchor_y_pct)) / 100.0) * vh;
    let mw = if menu_size.0.is_finite() {
        menu_size.0.max(0.0)
    } else {
        0.0
    };
    let mh = if menu_size.1.is_finite() {
        menu_size.1.max(0.0)
    } else {
        0.0
    };
    let mx = ((bw - mw) * 0.5).clamp(0.0, MENU_MARGIN);
    let my = ((bh - mh) * 0.5).clamp(0.0, MENU_MARGIN);
    let (min_x, min_y) = (bx + mx, by + my);
    let max_x = (bx + bw - mw - mx).max(min_x);
    let max_y = (by + bh - mh - my).max(min_y);
    let raw_x = if ax + mw > bx + bw - mx && ax - mw >= min_x {
        ax - mw
    } else {
        ax
    };
    let raw_y = if ay + mh > by + bh - my && ay - mh >= min_y {
        ay - mh
    } else {
        ay
    };
    Some((
        (raw_x.clamp(min_x, max_x) / vw * 100.0).clamp(0.0, 100.0),
        (raw_y.clamp(min_y, max_y) / vh * 100.0).clamp(0.0, 100.0),
    ))
}

pub(crate) fn clamp_pct_f64(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

pub(crate) fn trim_pct(value: f64) -> String {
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
