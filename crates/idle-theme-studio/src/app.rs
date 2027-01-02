//! Root Studio application component wiring `ItThemeProvider`, `studio.css`, and `ItAppShell`.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use idle_theme_core::{AppThemeDefaults, ThemeConfig, ThemeRegistry};
use idle_theme_css::SeriesNamespace;
use idle_theme_dioxus::{ItAppShell, ItThemeProvider};

use crate::STUDIO_CSS;
use crate::chrome::{StudioOverlays, StudioSidebar, StudioStatusFooter, StudioTopBar};
use crate::state::{StudioBootContext, StudioState};
use crate::views::render_view;

#[derive(Clone)]
struct ProviderSlice {
    config: ThemeConfig,
    registry: ThemeRegistry,
    defaults: AppThemeDefaults,
    os_prefers_dark: bool,
    series_namespace: SeriesNamespace,
    reduced_motion: bool,
    reduced_transparency: bool,
    inspect_spacing: bool,
}

impl PartialEq for ProviderSlice {
    fn eq(&self, other: &Self) -> bool {
        self.config == other.config
            && self.registry.custom_themes() == other.registry.custom_themes()
            && self.defaults == other.defaults
            && self.os_prefers_dark == other.os_prefers_dark
            && self.series_namespace == other.series_namespace
            && self.reduced_motion == other.reduced_motion
            && self.reduced_transparency == other.reduced_transparency
            && self.inspect_spacing == other.inspect_spacing
    }
}

/// Zero-argument root component launched by `dioxus::LaunchBuilder::desktop()`.
#[component]
pub fn StudioApp() -> Element {
    let boot = try_use_context::<StudioBootContext>().unwrap_or_default();
    rsx! { StudioWorkbench { boot } }
}

/// Parameterized workbench root used directly by headless `dioxus-ssr` tests.
#[component]
pub fn StudioWorkbench(boot: StudioBootContext) -> Element {
    let state = use_signal(|| StudioState::from_boot(boot));
    let slice_memo = use_memo(move || {
        let st = state.read();
        ProviderSlice {
            config: st.config.clone(),
            registry: st.registry.clone(),
            defaults: st.host_defaults(),
            os_prefers_dark: st.os_prefers_dark_sim,
            series_namespace: st.series_namespace(),
            reduced_motion: st.simulate_reduced_motion,
            reduced_transparency: st.simulate_reduced_transparency,
            inspect_spacing: st.inspect_spacing,
        }
    });
    let slice = slice_memo.read().clone();

    rsx! {
        ItThemeProvider {
            config: slice.config,
            registry: slice.registry,
            defaults: slice.defaults,
            os_prefers_dark: slice.os_prefers_dark,
            inject_base_css: true,
            series_namespace: slice.series_namespace,
            theme_label_overrides: BTreeMap::new(),
            reduced_motion: slice.reduced_motion,
            reduced_transparency: slice.reduced_transparency,
            debug_spacing: slice.inspect_spacing,
            div {
                class: "studio-workspace",
                "data-it-inspect": slice.inspect_spacing.then_some("spacing"),
                StudioBaseStylesheet {}
                ItAppShell {
                    topbar: rsx! { StudioTopBar { state } },
                    sidebar: rsx! { StudioSidebar { state } },
                    footer: rsx! { StudioStatusFooter { state } },
                    ActiveStudioView { state }
                }
                StudioOverlays { state }
            }
        }
    }
}

#[component]
fn StudioBaseStylesheet() -> Element {
    rsx! {
        style { id: "studio-ui", "{STUDIO_CSS}" }
    }
}

#[component]
fn ActiveStudioView(state: Signal<StudioState>) -> Element {
    let active_view = use_memo(move || state.read().active_view);
    render_view(*active_view.read(), state)
}
