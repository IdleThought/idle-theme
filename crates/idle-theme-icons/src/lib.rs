//! Unified monochrome SVG icon registry keyed by [`IconId`].
//!
//! All glyphs share a uniform `24x24` viewBox, `[2, 22]` stroke-safe grid,
//! `stroke="currentColor"`, `stroke-width="1.75"`, and round caps/joins.

#![forbid(unsafe_code)]

pub mod defs_actions;
pub mod defs_audio;
pub mod defs_domain;
pub mod defs_lab;
pub mod defs_nav;
pub mod defs_notify;
pub mod group;
pub mod id;
pub mod render;
pub mod spec;

pub use group::{IconCategory, IconGroup, IconGroupDisposition};
pub use id::{IconId, IconSize, ParseIconIdError};
pub use render::{render_inner_svg, render_svg};
pub use spec::{
    ALL_ICONS, IconSpec, STROKE_LINECAP, STROKE_LINEJOIN, STROKE_WIDTH, SvgPrimitive, VIEWBOX,
};
