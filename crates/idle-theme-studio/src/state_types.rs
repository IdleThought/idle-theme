//! Core Studio navigation enums, consuming app profiles, and persistence/toast record types.

use std::collections::BTreeMap;
use std::path::PathBuf;

use idle_theme_check::LintRuleId;
use idle_theme_core::{
    AppThemeDefaults, DEFAULT_DARK_THEME_ID, DEFAULT_LIGHT_THEME_ID, HexColor,
    IDLE_MARKET_DEFAULTS, IDLE_RESOURCE_DEFAULTS, IDLE_SIM_CRAFT_DEFAULTS, IDLE_SYNC_DEFAULTS,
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
                "Interactive showcase for canonical It* primitives across all 5 categories with live state toggles and real overlay triggers."
            }
            Self::IconBrowser => {
                "Searchable catalog spanning all 71 IconId variants and 36 semantic groups with optical size switching and ARIA inspector."
            }
            Self::DensityLab => {
                "Side-by-side Comfortable vs Compact and Liquid vs Crisp workspace comparison paired with the spacing overlay inspector."
            }
            Self::SettingsPreview => {
                "Host simulator for the real ItAppearanceSettingsPanel across idle-market, idle-resource, idle-sync, and idle-sim-craft."
            }
            Self::ContractInspector => {
                "Live read-only audit dashboard powered by idle-theme-check covering IT001-IT012, allowlists, proposal template, and SHA-256 digests."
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

/// Consuming application profiles simulated in the workbench and View 6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppProfileId {
    IdleMarket,
    #[default]
    IdleResource,
    IdleSync,
    IdleSimCraft,
}

/// Plan alias for [`AppProfileId`].
pub type SimulatedAppProfile = AppProfileId;

impl AppProfileId {
    /// All 4 supported consuming application profiles.
    pub const ALL: [Self; 4] = [
        Self::IdleMarket,
        Self::IdleResource,
        Self::IdleSync,
        Self::IdleSimCraft,
    ];

    /// Canonical application identifier string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IdleMarket => "idle-market",
            Self::IdleResource => "idle-resource",
            Self::IdleSync => "idle-sync",
            Self::IdleSimCraft => "idle-sim-craft",
        }
    }

    /// Locked `AppThemeDefaults` constant from `idle-theme-core`.
    #[must_use]
    pub const fn defaults(self) -> AppThemeDefaults {
        match self {
            Self::IdleMarket => IDLE_MARKET_DEFAULTS,
            Self::IdleResource => IDLE_RESOURCE_DEFAULTS,
            Self::IdleSync => IDLE_SYNC_DEFAULTS,
            Self::IdleSimCraft => IDLE_SIM_CRAFT_DEFAULTS,
        }
    }

    /// Domain chart series alias namespace for this profile.
    #[must_use]
    pub const fn series_namespace(self) -> SeriesNamespace {
        match self {
            Self::IdleMarket => SeriesNamespace::Market,
            Self::IdleResource => SeriesNamespace::Telemetry,
            Self::IdleSync | Self::IdleSimCraft => SeriesNamespace::None,
        }
    }

    /// Per-app theme display label overrides keyed by canonical theme ID.
    #[must_use]
    pub fn theme_label_overrides(self) -> BTreeMap<String, String> {
        let mut map = BTreeMap::new();
        if matches!(self, Self::IdleMarket) {
            map.insert(
                "kit-violet-dark".to_string(),
                "KIT Violet (31d Compliance)".to_string(),
            );
            map.insert(
                "kit-violet-light".to_string(),
                "KIT Violet Daylight (31d)".to_string(),
            );
        }
        map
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
