//! Live in-memory contract snapshot and allowlist data for View 7.

use core::fmt::Write as _;

use idle_theme_check::{
    WcagMatrixSummary, canonical_components, render_contract_files, render_ts_files, sha256_hex,
    verify_all_builtin_wcag,
};
use serde_json::Value;

use crate::state::AppProfileId;
pub use crate::views::contract_rules::{
    GUARDRAIL_RULES, GuardrailRuleMeta, RuleSeverityFilter, filter_rules,
};

/// Section filter tabs displayed at the top of View 7 (`Guardrail Contract Inspector`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ContractTab {
    #[default]
    All,
    Rules,
    Allowlists,
    Proposal,
    Artifacts,
}

impl ContractTab {
    /// Stable tab identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Rules => "rules",
            Self::Allowlists => "allowlists",
            Self::Proposal => "proposal",
            Self::Artifacts => "artifacts",
        }
    }

    /// Parses a tab identifier back into a [`ContractTab`].
    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "rules" => Self::Rules,
            "allowlists" => Self::Allowlists,
            "proposal" => Self::Proposal,
            "artifacts" => Self::Artifacts,
            _ => Self::All,
        }
    }

    /// Returns `true` when `target` should render under the active tab filter.
    #[must_use]
    pub const fn shows(self, target: Self) -> bool {
        matches!(self, Self::All) || self as u8 == target as u8
    }
}

/// Raw contract artifact preview mode inside View 7.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ArtifactPreviewKind {
    #[default]
    None,
    ContractMd,
    ManifestJson,
}

impl ArtifactPreviewKind {
    /// Stable segmented control identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::ContractMd => "contract-md",
            Self::ManifestJson => "manifest-json",
        }
    }

    /// Parses a segmented control identifier back into an [`ArtifactPreviewKind`].
    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "contract-md" => Self::ContractMd,
            "manifest-json" => Self::ManifestJson,
            _ => Self::None,
        }
    }
}

/// Initial View 7 state (supports deterministic headless `dioxus-ssr` testing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractInspectorInit {
    pub active_tab: ContractTab,
    pub rule_query: String,
    pub severity_filter: RuleSeverityFilter,
    pub allowlist_app: Option<AppProfileId>,
    pub proposal_app: AppProfileId,
    pub artifact_preview: ArtifactPreviewKind,
}

impl Default for ContractInspectorInit {
    fn default() -> Self {
        Self {
            active_tab: ContractTab::All,
            rule_query: String::new(),
            severity_filter: RuleSeverityFilter::All,
            allowlist_app: None,
            proposal_app: AppProfileId::IdleMarket,
            artifact_preview: ArtifactPreviewKind::None,
        }
    }
}

/// Concrete allowlisted domain namespace summary for one consuming application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowlistAppEntry {
    pub app: AppProfileId,
    pub file_scope: &'static str,
    pub guardrail_note: &'static str,
    pub manifest_vars: Vec<String>,
    pub domain_vars: &'static [&'static str],
}

const NIKKE_DOMAIN_VARS: &[&str] = &[
    "--status-cliff",
    "--burst-1",
    "--burst-1-bg",
    "--burst-2",
    "--burst-2-bg",
    "--burst-3",
    "--burst-3-bg",
    "--elem-fire",
    "--elem-water",
    "--elem-wind",
    "--elem-electric",
    "--elem-iron",
    "--ol-standard-bg",
    "--ol-standard-text",
    "--ol-blue-bg",
    "--ol-blue-border",
    "--ol-blue-text",
    "--ol-black-bg",
    "--ol-black-border",
    "--ol-black-text",
];

/// In-memory SHA-256 digest and size summary for one generated contract/bridge file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactDigestEntry {
    pub path: String,
    pub sha256: String,
    pub lines: usize,
    pub bytes: usize,
}

/// Cached read-only snapshot computed strictly in-memory via `idle-theme-check`.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveContractSnapshot {
    pub artifacts: Vec<ArtifactDigestEntry>,
    pub allowlists: Vec<AllowlistAppEntry>,
    pub wcag: WcagMatrixSummary,
    pub component_count: usize,
    pub contract_md: String,
    pub manifest_json: String,
}

/// Computes all 8 deterministic artifacts, SHA-256 digests, allowlists, and 16x11 WCAG summary.
#[must_use]
pub fn build_live_contract_snapshot() -> LiveContractSnapshot {
    let ai_files = render_contract_files().unwrap_or_default();
    let ts_files = render_ts_files(false);
    let contract_md = ai_files
        .get("AI_UI_CONTRACT.md")
        .cloned()
        .unwrap_or_default();
    let manifest_json = ai_files.get("manifest.json").cloned().unwrap_or_default();

    let mut artifacts = Vec::with_capacity(ai_files.len() + ts_files.len());
    for (name, content) in &ai_files {
        artifacts.push(digest_entry("ai", name, content));
    }
    for (name, content) in &ts_files {
        artifacts.push(digest_entry("ts", name, content));
    }

    LiveContractSnapshot {
        artifacts,
        allowlists: parse_allowlists(&manifest_json),
        wcag: verify_all_builtin_wcag(),
        component_count: canonical_components().len(),
        contract_md,
        manifest_json,
    }
}

/// Truncates `content` to at most `max_lines` lines for inline read-only textarea previews.
#[must_use]
pub fn artifact_excerpt(content: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = content.lines().collect();
    if lines.len() <= max_lines {
        return content.to_string();
    }
    let mut out = lines[..max_lines].join("\n");
    let _ = write!(
        out,
        "\n... ({} more lines; use Copy Full to copy entire artifact)",
        lines.len() - max_lines
    );
    out
}

/// Formats a `sha256sum`-style digest manifest covering all 8 generated artifacts.
#[must_use]
pub fn format_checksum_manifest(artifacts: &[ArtifactDigestEntry]) -> String {
    let mut out = String::with_capacity(artifacts.len() * 96);
    for entry in artifacts {
        let _ = writeln!(out, "{}  {}", entry.sha256, entry.path);
    }
    out
}

fn digest_entry(dir: &str, name: &str, content: &str) -> ArtifactDigestEntry {
    ArtifactDigestEntry {
        path: format!("{dir}/{name}"),
        sha256: sha256_hex(content.as_bytes()),
        lines: content.lines().count(),
        bytes: content.len(),
    }
}

fn parse_allowlists(manifest_json: &str) -> Vec<AllowlistAppEntry> {
    let parsed: Option<Value> = serde_json::from_str(manifest_json).ok();
    let ns_obj = parsed
        .as_ref()
        .and_then(|v| v.get("allowlisted_domain_namespaces"))
        .and_then(Value::as_object);
    let read_vars = |app: &str| -> Vec<String> {
        ns_obj
            .and_then(|obj| obj.get(app))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };

    vec![
        AllowlistAppEntry {
            app: AppProfileId::IdleMarket,
            file_scope: "SeriesNamespace::Market + standalone print kit_report/html.rs",
            guardrail_note: "8 market series vars plus 8 derived fills; raw hex banned outside print report HTML.",
            manifest_vars: read_vars("idle-market"),
            domain_vars: &[],
        },
        AllowlistAppEntry {
            app: AppProfileId::IdleResource,
            file_scope: "SeriesNamespace::Telemetry + Win32 tray/renderer/draw.rs",
            guardrail_note: "8 telemetry series vars plus 8 derived fills; tray halos source ink from ResolvedTheme.",
            manifest_vars: read_vars("idle-resource"),
            domain_vars: &[],
        },
        AllowlistAppEntry {
            app: AppProfileId::IdleSync,
            file_scope: "domain_layout.css (webview_bounds.rs) + generated ts/icons.ts + youtube_browse_bridge.js",
            guardrail_note: "6 Rust-coupled layout px vars, generated ts/icons.ts SVG allowance, and external YouTube .idlesync-q-pill.",
            manifest_vars: read_vars("idle-sync"),
            domain_vars: &[],
        },
        AllowlistAppEntry {
            app: AppProfileId::IdleSimCraft,
            file_scope: "assets/styles/domain_nikke.css + server.rs (/auth/blablalink-popup)",
            guardrail_note: "20 NIKKE domain vars including --status-cliff (excluded from LEGACY_ALIAS_CSS); OAuth popup external SDK allowed.",
            manifest_vars: read_vars("idle-sim-craft"),
            domain_vars: NIKKE_DOMAIN_VARS,
        },
    ]
}
