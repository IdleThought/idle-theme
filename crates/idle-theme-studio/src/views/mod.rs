//! Studio view module exports and route dispatcher.

pub mod contract_artifacts;
pub mod contract_data;
pub mod contract_inspector;
pub mod contract_rules;
pub mod density_lab;
pub mod density_lab_panes;
pub mod editor;
pub mod editor_audit;
pub mod editor_export;
pub mod editor_slots;
pub mod gallery;
mod gallery_containers;
pub mod gallery_controls;
mod gallery_controls_forms;
pub mod gallery_data;
mod gallery_data_composable;
pub mod gallery_feedback;
mod gallery_feedback_overlays;
pub mod gallery_orchestration;
mod gallery_orchestration_rich;
mod gallery_orchestration_workspace;
pub mod gallery_shell;
pub mod icons;
pub mod icons_detail;
pub mod overview;
pub mod overview_palette;
pub mod overview_sections;
pub mod settings_preview;
pub mod settings_preview_meta;

use dioxus::prelude::*;

use crate::state::{StudioState, StudioView};

/// Dispatches the active Studio route to its full interactive workbench view.
pub fn render_active_view(state: Signal<StudioState>) -> Element {
    let view = state.read().active_view;
    render_view(view, state)
}

/// Dispatches an explicit [`StudioView`] without subscribing the caller to all of `StudioState`.
pub(crate) fn render_view(view: StudioView, state: Signal<StudioState>) -> Element {
    match view {
        StudioView::OverviewTokens => rsx! { overview::OverviewView { state } },
        StudioView::ThemeEditor => rsx! { editor::ThemeEditorView { state } },
        StudioView::ComponentGallery => rsx! { gallery::ComponentGalleryView { state } },
        StudioView::IconBrowser => rsx! { icons::IconBrowserView { state } },
        StudioView::DensityLab => rsx! { density_lab::DensityLabView { state } },
        StudioView::SettingsPreview => rsx! { settings_preview::SettingsPreviewView { state } },
        StudioView::ContractInspector => {
            rsx! { contract_inspector::ContractInspectorView { state } }
        }
    }
}
