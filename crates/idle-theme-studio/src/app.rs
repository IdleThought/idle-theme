//! Root Studio application component wiring `ItThemeProvider`, `studio.css`, and `ItAppShell`.

use dioxus::prelude::*;
use idle_theme_dioxus::{ItAppShell, ItThemeProvider};

use crate::STUDIO_CSS;
use crate::chrome::{StudioOverlays, StudioSidebar, StudioStatusFooter, StudioTopBar};
use crate::state::{StudioBootContext, StudioState};
use crate::views::render_active_view;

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
    let snap = state.read().clone();
    let defaults = snap.simulated_app.defaults();
    let series_namespace = snap.simulated_app.series_namespace();
    let theme_label_overrides = snap.simulated_app.theme_label_overrides();

    rsx! {
        ItThemeProvider {
            config: snap.config.clone(),
            registry: snap.registry.clone(),
            defaults: defaults,
            os_prefers_dark: snap.os_prefers_dark_sim,
            inject_base_css: true,
            series_namespace: series_namespace,
            theme_label_overrides: theme_label_overrides,
            reduced_motion: snap.simulate_reduced_motion,
            reduced_transparency: snap.simulate_reduced_transparency,
            debug_spacing: snap.inspect_spacing,
            div {
                class: "studio-workspace",
                "data-it-inspect": snap.inspect_spacing.then_some("spacing"),
                style { id: "studio-ui", "{STUDIO_CSS}" }
                ItAppShell {
                    topbar: rsx! { StudioTopBar { state } },
                    sidebar: rsx! { StudioSidebar { state } },
                    footer: rsx! { StudioStatusFooter { state } },
                    {render_active_view(state)}
                }
                StudioOverlays { state }
            }
        }
    }
}
