//! Thin native desktop launcher for Idle Theme Studio.

#![forbid(unsafe_code)]

#[cfg(feature = "desktop")]
fn main() {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
    use idle_theme_core::{ThemeRegistry, resolve_theme};
    use idle_theme_studio::{
        StudioApp, StudioBootContext, load_persisted_state, resolve_state_path,
    };

    let state_path = resolve_state_path();
    let loaded = load_persisted_state(state_path.as_deref());
    let mut registry = ThemeRegistry::new();
    for custom in &loaded.state.custom_themes {
        let _ = registry.upsert_custom(custom.clone());
    }
    let resolved = resolve_theme(
        &loaded.state.config,
        &registry,
        loaded.state.host_defaults(),
        loaded.state.os_prefers_dark_sim,
    );
    let canvas_hex = resolved.effective_palette().bg_canvas.to_hex_string();
    let color_scheme = resolved.kind.as_str();
    let frame0_head = format!(
        "<style>html, body {{ margin: 0; background: {canvas_hex}; color-scheme: {color_scheme}; }}</style>"
    );

    let window = WindowBuilder::new()
        .with_title("Idle Theme Studio")
        .with_inner_size(LogicalSize::new(1360.0, 860.0))
        .with_min_inner_size(LogicalSize::new(960.0, 640.0))
        .with_resizable(true);

    let cfg = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_disable_context_menu(false)
        .with_background_color(resolved.canvas_rgba_tuple())
        .with_custom_head(frame0_head);

    let boot = StudioBootContext {
        initial: loaded.state,
        state_path,
        persist_enabled: true,
        startup_notice: loaded.notice,
    };

    dioxus::LaunchBuilder::desktop()
        .with_cfg(cfg)
        .with_context(boot)
        .launch(StudioApp);
}

#[cfg(not(feature = "desktop"))]
fn main() {
    eprintln!(
        "idle-theme-studio was built without the 'desktop' feature; enable --features desktop to launch the GUI."
    );
}
