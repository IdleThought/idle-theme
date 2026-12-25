//! File discovery, classification, and deterministic workspace walking.

pub mod css;
pub mod rust;
pub mod rust_rsx;
pub mod script;
mod walk;
pub mod web;

pub use walk::{FileKind, ScannedFile, walk_files};
