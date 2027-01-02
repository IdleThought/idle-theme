//! Core Studio navigation enums, host capability presets, and persistence/toast record types.

use std::path::PathBuf;

use idle_theme_check::LintRuleId;
use idle_theme_core::{
    AppThemeDefaults, DEFAULT_APP_THEME_DEFAULTS, DEFAULT_DARK_THEME_ID, DEFAULT_LIGHT_THEME_ID,
    HexColor,
};
use idle_theme_css::SeriesNamespace;
use idle_theme_dioxus::{ItAlertTone, ItDualProfileState, ItProfileKind};
use idle_theme_icons::IconId;
use serde::{Deserialize, Serialize};

use crate::persistence::StudioPersistedState;

/// All 7 interactive workbench routes in canonical sidebar order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StudioView {
    #[default]
    OverviewTokens,
    ThemeEditor,
    ComponentGallery,
    IconBrowser,
    DensityLab,
    SettingsPreview,
    ContractInspector,
}

impl StudioView {
    /// Complete ordered list of all 7 Studio views.
    pub const ALL: [Self; 7] = [
        Self::OverviewTokens,
        Self::ThemeEditor,
        Self::ComponentGallery,
        Self::IconBrowser,
        Self::DensityLab,
        Self::SettingsPreview,
        Self::ContractInspector,
    ];

    /// Primary Design System navigation group (Views 1-4).
    pub const DESIGN_GROUP: [Self; 4] = [
        Self::OverviewTokens,
        Self::ThemeEditor,
        Self::ComponentGallery,
        Self::IconBrowser,
    ];

    /// Secondary Verification navigation group (Views 5-7).
    pub const VERIFY_GROUP: [Self; 3] = [
        Self::DensityLab,
        Self::SettingsPreview,
        Self::ContractInspector,
    ];

    /// Stable kebab-case route identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OverviewTokens => "overview-tokens",
            Self::ThemeEditor => "theme-editor",
            Self::ComponentGallery => "component-gallery",
            Self::IconBrowser => "icon-browser",
            Self::DensityLab => "density-lab",
            Self::SettingsPreview => "settings-preview",
            Self::ContractInspector => "contract-inspector",
        }
    }

    /// Sidebar and header display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OverviewTokens => "Overview & Tokens",
            Self::ThemeEditor => "Theme Editor",
            Self::ComponentGallery => "Component Gallery",
            Self::IconBrowser => "Icon Browser",
            Self::DensityLab => "Density & Layout Lab",
            Self::SettingsPreview => "Settings Panel Preview",
            Self::ContractInspector => "Guardrail Contract Inspector",
        }
    }

    /// Distinct canonical icon for each sidebar entry (`IconId::Settings` for Theme Editor).
    #[must_use]
    pub const fn icon(self) -> IconId {
        match self {
            Self::OverviewTokens => IconId::LayoutGrid,
            Self::ThemeEditor => IconId::Settings,
            Self::ComponentGallery => IconId::Layers,
            Self::IconBrowser => IconId::Search,
            Self::DensityLab => IconId::PanelLeft,
            Self::SettingsPreview => IconId::Home,
            Self::ContractInspector => IconId::ShieldCheck,
        }
    }

    /// Short summary describing what the full view implements.
    #[must_use]
    pub const fn summary(self) -> &'static str {
        match self {
            Self::OverviewTokens => {
                "Living token reference for all 20 palette slots, typography, 4px spacing ruler, radii, glass planes, and z-index tiers."
            }
            Self::ThemeEditor => {
                "Live 20-slot palette editor, polarity-aware swatch tester, 13-pair WCAG 2.1 matrix, JSON import/export, and Rust snippet promoter."
            }
            Self::ComponentGallery => {
                "Interactive showcase for canonical It* primitives across all 6 categories with live state toggles and real overlay triggers."
            }
            Self::IconBrowser => {
                "Searchable catalog spanning all 102 IconId variants and 37 semantic groups with optical size switching and ARIA inspector."
            }
            Self::DensityLab => {
                "Side-by-side Comfortable vs Compact and Liquid vs Crisp workspace comparison paired with the spacing overlay inspector."
            }
            Self::SettingsPreview => {
                "Generic host preview for the real ItAppearanceSettingsPanel with toggleable dual-profile and series-label capabilities."
            }
            Self::ContractInspector => {
                "Live read-only audit dashboard powered by idle-theme-check covering IT001-IT022, optional namespaces, proposal template, and SHA-256 digests."
            }
        }
    }

    /// Target implementation wave for the full view body.
    #[must_use]
    pub const fn target_wave(self) -> &'static str {
        match self {
            Self::OverviewTokens | Self::ThemeEditor | Self::IconBrowser => "Wave S2",
            Self::ComponentGallery | Self::DensityLab => "Wave S3",
            Self::SettingsPreview | Self::ContractInspector => "Wave S4",
        }
    }

    /// Optional numeric count badge displayed on sidebar items.
    #[must_use]
    pub fn badge_text(self) -> Option<String> {
        match self {
            Self::IconBrowser => Some(IconId::ALL.len().to_string()),
            Self::ContractInspector => Some(LintRuleId::ALL.len().to_string()),
            _ => None,
        }
    }
}

/// Optional chart series alias label preset previewed across Studio views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SeriesLabelPreset {
    #[default]
    Generic,
    Market,
    Telemetry,
}

impl SeriesLabelPreset {
    /// Complete ordered list of chart series label presets.
    pub const ALL: [Self; 3] = [Self::Generic, Self::Market, Self::Telemetry];

    /// Stable kebab-case identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Generic => "generic",
            Self::Market => "market",
            Self::Telemetry => "telemetry",
        }
    }

    /// Parses a kebab-case identifier into a [`SeriesLabelPreset`].
    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "market" => Self::Market,
            "telemetry" => Self::Telemetry,
            _ => Self::Generic,
        }
    }

    /// Compact segmented-control display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Generic => "Generic (1-8)",
            Self::Market => "Market",
            Self::Telemetry => "Telemetry",
        }
    }

    /// Readout summary describing emitted CSS alias variables.
    #[must_use]
    pub const fn namespace_summary(self) -> &'static str {
        match self {
            Self::Generic => "Generic (Series 1..8)",
            Self::Market => "Market (--series-price..)",
            Self::Telemetry => "Telemetry (--series-cpu..)",
        }
    }

    /// Converts into `idle-theme-css`'s [`SeriesNamespace`].
    #[must_use]
    pub const fn to_series_namespace(self) -> SeriesNamespace {
        match self {
            Self::Generic => SeriesNamespace::None,
            Self::Market => SeriesNamespace::Market,
            Self::Telemetry => SeriesNamespace::Telemetry,
        }
    }
}

/// Returns generic [`AppThemeDefaults`] with optional dual-profile support toggled.
#[must_use]
pub const fn host_defaults_for(dual_profile_enabled: bool) -> AppThemeDefaults {
    AppThemeDefaults {
        supports_dual_profile: dual_profile_enabled,
        ..DEFAULT_APP_THEME_DEFAULTS
    }
}

const fn default_true() -> bool {
    true
}

fn default_kit_dark_theme_id() -> String {
    "kit-violet-dark".to_string()
}

fn default_std_light_theme_id() -> String {
    DEFAULT_LIGHT_THEME_ID.to_string()
}

fn default_kit_light_theme_id() -> String {
    "kit-violet-light".to_string()
}

/// Serializable mirror of [`ItDualProfileState`] stored in `studio_state.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DualProfileRecord {
    pub active_kit: bool,
    pub standard_theme_id: String,
    #[serde(default = "default_kit_dark_theme_id")]
    pub kit_theme_id: String,
    #[serde(default = "default_std_light_theme_id")]
    pub standard_light_theme_id: String,
    #[serde(default = "default_kit_light_theme_id")]
    pub kit_light_theme_id: String,
    pub standard_accent_override: Option<HexColor>,
    pub kit_accent_override: Option<HexColor>,
    #[serde(default = "default_true")]
    pub enforce_distinct_profile_themes: bool,
}

impl Default for DualProfileRecord {
    fn default() -> Self {
        Self {
            active_kit: false,
            standard_theme_id: DEFAULT_DARK_THEME_ID.to_string(),
            kit_theme_id: default_kit_dark_theme_id(),
            standard_light_theme_id: default_std_light_theme_id(),
            kit_light_theme_id: default_kit_light_theme_id(),
            standard_accent_override: None,
            kit_accent_override: None,
            enforce_distinct_profile_themes: true,
        }
    }
}

impl DualProfileRecord {
    /// Converts into `idle-theme-dioxus`'s [`ItDualProfileState`].
    #[must_use]
    pub fn to_dual_profile_state(&self) -> ItDualProfileState {
        ItDualProfileState {
            active_profile: if self.active_kit {
                ItProfileKind::Kit31d
            } else {
                ItProfileKind::Standard
            },
            standard_theme_id: self.standard_theme_id.clone(),
            kit_theme_id: self.kit_theme_id.clone(),
            standard_light_theme_id: Some(self.standard_light_theme_id.clone()),
            kit_light_theme_id: Some(self.kit_light_theme_id.clone()),
            standard_accent_override: self.standard_accent_override,
            kit_accent_override: self.kit_accent_override,
            enforce_distinct_profile_themes: self.enforce_distinct_profile_themes,
        }
    }

    /// Converts from `idle-theme-dioxus`'s [`ItDualProfileState`].
    #[must_use]
    pub fn from_dual_profile_state(dp: &ItDualProfileState) -> Self {
        Self {
            active_kit: dp.active_profile == ItProfileKind::Kit31d,
            standard_theme_id: dp.standard_theme_id.clone(),
            kit_theme_id: dp.kit_theme_id.clone(),
            standard_light_theme_id: dp
                .standard_light_theme_id
                .clone()
                .unwrap_or_else(default_std_light_theme_id),
            kit_light_theme_id: dp
                .kit_light_theme_id
                .clone()
                .unwrap_or_else(default_kit_light_theme_id),
            standard_accent_override: dp.standard_accent_override,
            kit_accent_override: dp.kit_accent_override,
            enforce_distinct_profile_themes: dp.enforce_distinct_profile_themes,
        }
    }
}

/// Transient toast notification displayed in the global `ItToastStack`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastItem {
    pub id: u64,
    pub tone: ItAlertTone,
    pub heading: String,
    pub body: Option<String>,
}

/// Read-only modal payload shown when clipboard access falls back to inline selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyFallbackState {
    pub label: String,
    pub content: String,
}

/// Persistence state surfaced in the global `ItStatusFooter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PersistenceStatus {
    #[default]
    SessionOnly,
    Saved,
    SaveError,
}

impl PersistenceStatus {
    /// Human-readable status footer label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SessionOnly => "Session only",
            Self::Saved => "Saved locally",
            Self::SaveError => "Save failed",
        }
    }
}

/// Boot-time context injected by `main.rs` (defaults to in-memory test mode).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StudioBootContext {
    pub initial: StudioPersistedState,
    pub state_path: Option<PathBuf>,
    pub persist_enabled: bool,
    pub startup_notice: Option<String>,
}
