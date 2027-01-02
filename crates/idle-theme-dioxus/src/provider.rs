//! Theme context provider, stylesheet emitter, and per-zone density override wrapper.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use idle_theme_core::{
    AmbientGlowLevel, AppThemeDefaults, CornerStyle, Density, GlassIntensity, ItTooltipConfig,
    ResolvedTheme, ThemeConfig, ThemeKind, ThemeRegistry, resolve_theme,
};
use idle_theme_css::{
    COMPONENTS_CSS, EmitOptions, LEGACY_ALIAS_CSS, SETTINGS_PANEL_CSS, ScopeTarget,
    SeriesNamespace, TOKENS_CSS, emit_theme_css,
};

use crate::overlay_portal::{ItOverlayContext, ItTooltipLayer};
use crate::util::join_classes;

/// Resolved runtime theme state provided to descendants by [`ItThemeProvider`].
#[derive(Debug, Clone)]
pub struct ItThemeContext {
    /// Active persisted configuration.
    pub config: ThemeConfig,
    /// Theme registry containing built-in and custom themes.
    pub registry: ThemeRegistry,
    /// Application defaults applied when config is omitted or reset.
    pub defaults: AppThemeDefaults,
    /// Fully resolved theme snapshot with vibe tweaks applied.
    pub resolved: ResolvedTheme,
    /// Caller-supplied OS dark-mode flag.
    pub os_prefers_dark: bool,
    /// Active domain chart series alias namespace.
    pub series_namespace: SeriesNamespace,
    /// Optional per-app display label overrides keyed by theme ID.
    pub theme_label_overrides: BTreeMap<String, String>,
    /// Centralized tooltip enablement, timing, and width configuration.
    pub tooltip_config: ItTooltipConfig,
}

impl PartialEq for ItThemeContext {
    fn eq(&self, other: &Self) -> bool {
        self.config == other.config
            && self.registry.custom_themes() == other.registry.custom_themes()
            && self.defaults == other.defaults
            && self.resolved == other.resolved
            && self.os_prefers_dark == other.os_prefers_dark
            && self.series_namespace == other.series_namespace
            && self.theme_label_overrides == other.theme_label_overrides
            && self.tooltip_config == other.tooltip_config
    }
}

impl Default for ItThemeContext {
    fn default() -> Self {
        let defaults = AppThemeDefaults::default();
        let config = ThemeConfig::default_for(defaults);
        let registry = ThemeRegistry::new();
        let resolved = resolve_theme(&config, &registry, defaults, true);
        Self {
            config,
            registry,
            defaults,
            resolved,
            os_prefers_dark: true,
            series_namespace: SeriesNamespace::None,
            theme_label_overrides: BTreeMap::new(),
            tooltip_config: ItTooltipConfig::default(),
        }
    }
}

impl ItThemeContext {
    /// Returns an overridden display label for `id`, or `default_name` when unset.
    #[must_use]
    pub fn display_name_for<'a>(&'a self, id: &str, default_name: &'a str) -> &'a str {
        self.theme_label_overrides
            .get(id)
            .map(String::as_str)
            .unwrap_or(default_name)
    }
}

/// Attempts to read the nearest [`ItThemeContext`] from Dioxus context.
#[must_use]
pub fn try_use_it_theme() -> Option<ItThemeContext> {
    try_use_context::<Signal<ItThemeContext>>().map(|sig| sig.read().clone())
}

/// Zero-clone reader returning only the active [`ThemeKind`].
pub(crate) fn try_use_it_theme_kind() -> Option<ThemeKind> {
    try_use_context::<Signal<ItThemeContext>>().map(|sig| sig.read().resolved.kind)
}

/// Zero-clone reader returning the active [`ThemeKind`] and effective primary accent.
pub(crate) fn try_use_it_theme_kind_and_accent() -> Option<(ThemeKind, idle_theme_core::HexColor)> {
    try_use_context::<Signal<ItThemeContext>>().map(|sig| {
        let ctx = sig.read();
        (
            ctx.resolved.kind,
            ctx.resolved.effective_palette.accent_primary,
        )
    })
}

/// Reads the nearest [`ItThemeContext`], falling back to defaults if no provider is mounted.
#[must_use]
pub fn use_it_theme() -> ItThemeContext {
    try_use_it_theme().unwrap_or_default()
}

/// Properties for [`ItThemeProvider`].
#[derive(Props, Clone)]
pub struct ItThemeProviderProps {
    /// Active theme configuration; defaults to `ThemeConfig::default_for(defaults)`.
    #[props(optional)]
    pub config: Option<ThemeConfig>,
    /// Theme registry holding built-in and custom definitions.
    #[props(default)]
    pub registry: ThemeRegistry,
    /// Per-application theme defaults.
    #[props(default)]
    pub defaults: AppThemeDefaults,
    /// OS dark-mode preference passed in by the host application.
    #[props(default = true)]
    pub os_prefers_dark: bool,
    /// Emits static token, component, and settings stylesheets when `true`.
    #[props(default = true)]
    pub inject_base_css: bool,
    /// Opt-in emission of `LEGACY_ALIAS_CSS` (strictly excludes `--status-cliff`).
    #[props(default = cfg!(feature = "legacy-aliases"))]
    pub legacy_aliases: bool,
    /// Optional domain chart series alias namespace (`Market` or `Telemetry`).
    #[props(default)]
    pub series_namespace: SeriesNamespace,
    /// Optional display label overrides keyed by canonical theme ID.
    #[props(default)]
    pub theme_label_overrides: BTreeMap<String, String>,
    /// Centralized tooltip policy applied to all descendant `ItTooltip` wrappers.
    #[props(default)]
    pub tooltip_config: ItTooltipConfig,
    /// Forces reduced-motion simulation via `data-it-reduced-motion="true"`.
    #[props(default)]
    pub reduced_motion: bool,
    /// Forces reduced-transparency simulation via `data-it-reduced-transparency="true"`.
    #[props(default)]
    pub reduced_transparency: bool,
    /// Enables Studio box-model debug outlines via `data-it-debug-spacing="true"`.
    #[props(default)]
    pub debug_spacing: bool,
    /// Optional extra CSS classes appended to `.it-root`.
    #[props(optional, into)]
    pub class: Option<String>,
    /// Child application tree.
    pub children: Element,
}

impl PartialEq for ItThemeProviderProps {
    fn eq(&self, other: &Self) -> bool {
        self.config == other.config
            && self.registry.custom_themes() == other.registry.custom_themes()
            && self.defaults == other.defaults
            && self.os_prefers_dark == other.os_prefers_dark
            && self.inject_base_css == other.inject_base_css
            && self.legacy_aliases == other.legacy_aliases
            && self.series_namespace == other.series_namespace
            && self.theme_label_overrides == other.theme_label_overrides
            && self.tooltip_config == other.tooltip_config
            && self.reduced_motion == other.reduced_motion
            && self.reduced_transparency == other.reduced_transparency
            && self.debug_spacing == other.debug_spacing
            && self.class == other.class
            && self.children == other.children
    }
}

/// Root theme provider emitting `<style>` blocks, `data-it-*` attributes, and context.
#[component]
pub fn ItThemeProvider(props: ItThemeProviderProps) -> Element {
    let effective_cfg = props
        .config
        .unwrap_or_else(|| ThemeConfig::default_for(props.defaults));
    let mut ctx_signal = use_context_provider(|| {
        let resolved = resolve_theme(
            &effective_cfg,
            &props.registry,
            props.defaults,
            props.os_prefers_dark,
        );
        Signal::new(ItThemeContext {
            config: effective_cfg.clone(),
            registry: props.registry.clone(),
            defaults: props.defaults,
            resolved,
            os_prefers_dark: props.os_prefers_dark,
            series_namespace: props.series_namespace,
            theme_label_overrides: props.theme_label_overrides.clone(),
            tooltip_config: props.tooltip_config,
        })
    });
    let resolved = {
        let cur = ctx_signal.peek();
        let inputs_same = cur.config == effective_cfg
            && cur.registry.custom_themes() == props.registry.custom_themes()
            && cur.defaults == props.defaults
            && cur.os_prefers_dark == props.os_prefers_dark;
        let all_same = inputs_same
            && cur.series_namespace == props.series_namespace
            && cur.theme_label_overrides == props.theme_label_overrides
            && cur.tooltip_config == props.tooltip_config;
        let next_resolved = if inputs_same {
            cur.resolved
        } else {
            resolve_theme(
                &effective_cfg,
                &props.registry,
                props.defaults,
                props.os_prefers_dark,
            )
        };
        drop(cur);
        if !all_same {
            ctx_signal.set(ItThemeContext {
                config: effective_cfg,
                registry: props.registry,
                defaults: props.defaults,
                resolved: next_resolved,
                os_prefers_dark: props.os_prefers_dark,
                series_namespace: props.series_namespace,
                theme_label_overrides: props.theme_label_overrides,
                tooltip_config: props.tooltip_config,
            });
        }
        next_resolved
    };
    let mut overlay_ctx = use_context_provider(ItOverlayContext::new);
    overlay_ctx.set_tooltip_config(props.tooltip_config);
    let root_class = join_classes(&["it-root"], props.class.as_deref());

    rsx! {
        div {
            class: "{root_class}",
            "data-it-theme": "{resolved.theme_id()}",
            "data-it-kind": kind_attr(resolved.kind),
            "data-it-glass": glass_attr(resolved.glass),
            "data-it-glow": glow_attr(resolved.glow),
            "data-it-corners": corners_attr(resolved.corners),
            "data-it-density": density_attr(resolved.density),
            "data-it-reduced-motion": props.reduced_motion.then_some("true"),
            "data-it-reduced-transparency": props.reduced_transparency.then_some("true"),
            "data-it-debug-spacing": props.debug_spacing.then_some("true"),
            onpointerdown: move |_| overlay_ctx.notify_pointer_down(),
            onwheel: move |_| overlay_ctx.dismiss_tooltip(),
            onkeydown: move |evt| {
                if matches!(evt.key(), Key::Escape) {
                    overlay_ctx.notify_escape();
                }
            },
            ItBaseStylesheets {
                inject_base_css: props.inject_base_css,
                legacy_aliases: props.legacy_aliases,
            }
            ItThemeVarsStyle {
                resolved,
                series_namespace: props.series_namespace,
            }
            ItTooltipVarsStyle {
                max_width_px: props.tooltip_config.effective_max_width_px(),
                multiline_max_width_px: props.tooltip_config.effective_multiline_max_width_px(),
            }
            {props.children}
            ItTooltipLayer {}
        }
    }
}

#[component]
fn ItBaseStylesheets(inject_base_css: bool, legacy_aliases: bool) -> Element {
    rsx! {
        if inject_base_css {
            style { id: "it-tokens", "{TOKENS_CSS}" }
            style { id: "it-components", "{COMPONENTS_CSS}" }
            style { id: "it-settings-panel", "{SETTINGS_PANEL_CSS}" }
        }
        if legacy_aliases {
            style { id: "it-legacy-aliases", "{LEGACY_ALIAS_CSS}" }
        }
    }
}

#[component]
fn ItThemeVarsStyle(resolved: ResolvedTheme, series_namespace: SeriesNamespace) -> Element {
    let emit_opts = EmitOptions {
        scope: ScopeTarget::Root,
        series_namespace,
        emit_legacy_aliases: false,
        emit_modifiers: true,
    };
    let theme_css = emit_theme_css(&resolved, &emit_opts);
    rsx! {
        style { id: "it-theme-vars", "{theme_css}" }
    }
}

#[component]
fn ItTooltipVarsStyle(max_width_px: u16, multiline_max_width_px: u16) -> Element {
    let tooltip_vars_css = format!(
        ".it-root {{ --it-tooltip-max-w: {max_width_px}px; --it-tooltip-multiline-max-w: {multiline_max_width_px}px; }}"
    );
    rsx! {
        style { id: "it-tooltip-vars", "{tooltip_vars_css}" }
    }
}

/// Applies a per-zone `data-it-density="compact"|"comfortable"` override to a subtree.
#[component]
pub fn ItDensityZone(
    /// Target density override for descendants.
    density: Density,
    /// Optional extra CSS classes appended to `.it-density-zone`.
    #[props(optional, into)]
    class: Option<String>,
    /// Zone contents.
    children: Element,
) -> Element {
    let classes = join_classes(&["it-density-zone"], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            "data-it-density": density_attr(density),
            {children}
        }
    }
}

const fn kind_attr(kind: ThemeKind) -> &'static str {
    match kind {
        ThemeKind::Dark => "dark",
        ThemeKind::Light => "light",
    }
}

const fn glass_attr(glass: GlassIntensity) -> &'static str {
    match glass {
        GlassIntensity::Liquid => "liquid",
        GlassIntensity::Subtle => "subtle",
        GlassIntensity::Crisp => "crisp",
    }
}

const fn glow_attr(glow: AmbientGlowLevel) -> &'static str {
    match glow {
        AmbientGlowLevel::Off => "off",
        AmbientGlowLevel::Subtle => "subtle",
        AmbientGlowLevel::Vivid => "vivid",
    }
}

const fn corners_attr(corners: CornerStyle) -> &'static str {
    match corners {
        CornerStyle::Sharp => "sharp",
        CornerStyle::Modern => "modern",
        CornerStyle::Soft => "soft",
    }
}

pub(crate) const fn density_attr(density: Density) -> &'static str {
    match density {
        Density::Comfortable => "comfortable",
        Density::Compact => "compact",
    }
}
