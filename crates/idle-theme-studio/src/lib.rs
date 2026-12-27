//! Headless-testable library surface for `idle-theme-studio` (zero `dioxus::desktop` imports).

#![forbid(unsafe_code)]
// Dioxus 0.7 `#[component]` generates public `*Props` structs without `Debug`.
#![allow(missing_debug_implementations)]

pub mod app;
pub mod chrome;
pub mod clipboard;
pub mod persistence;
pub mod snippets;
pub mod state;
pub mod state_types;
pub mod views;

/// Private workbench CSS rules layered cleanly on top of `idle-theme-css`.
pub const STUDIO_CSS: &str = concat!(
    include_str!("../styles/studio.css"),
    "\n",
    include_str!("../styles/studio_lab.css"),
);

pub use app::{StudioApp, StudioWorkbench};
pub use clipboard::{ClipboardResult, copy_text_to_clipboard};
pub use persistence::{
    LoadStateOutcome, STUDIO_SCHEMA_VERSION, StudioPersistedState, corrupt_backup_path,
    export_theme_to_dir, load_persisted_state, resolve_data_dir, resolve_exports_dir,
    resolve_state_path, save_persisted_state, temp_state_path,
};
pub use snippets::{
    format_css_var_ref, format_icon_rust, format_icon_ts, format_proposal_template,
    format_rust_palette_const, format_theme_json,
};
pub use state::{
    CopyFallbackState, DualProfileRecord, PersistenceStatus, SeriesLabelPreset, StudioBootContext,
    StudioState, StudioView, ToastItem, host_defaults_for,
};
