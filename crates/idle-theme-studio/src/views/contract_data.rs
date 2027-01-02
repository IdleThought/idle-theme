//! Live in-memory contract snapshot and optional namespace data for View 7.

use core::fmt::Write as _;
use core::ops::Deref;
use std::sync::{Arc, OnceLock};

use idle_theme_check::{
    WcagMatrixSummary, canonical_components, render_contract_files, render_ts_files, sha256_hex,
    verify_all_builtin_wcag,
};
use serde_json::Value;

pub use crate::views::contract_rules::{
    GUARDRAIL_RULES, GuardrailRuleMeta, RuleSeverityFilter, filter_rules,
};

/// Section filter tabs displayed at the top of View 7 (`Guardrail Contract Inspector`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ContractTab {
    #[default]
    All,
    Rules,
    Namespaces,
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
            Self::Namespaces => "namespaces",
            Self::Proposal => "proposal",
            Self::Artifacts => "artifacts",
        }
    }

    /// Parses a tab identifier back into a [`ContractTab`].
    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "rules" => Self::Rules,
            "namespaces" => Self::Namespaces,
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
    pub namespace_filter: Option<String>,
    pub proposal_app_id: String,
    pub artifact_preview: ArtifactPreviewKind,
}

impl Default for ContractInspectorInit {
    fn default() -> Self {
        Self {
            active_tab: ContractTab::All,
            rule_query: String::new(),
            severity_filter: RuleSeverityFilter::All,
            namespace_filter: None,
            proposal_app_id: "<app-id>".to_string(),
            artifact_preview: ArtifactPreviewKind::None,
        }
    }
}

/// Optional series alias namespace parsed directly from `manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainNamespaceEntry {
    pub namespace_id: String,
    pub description: String,
    pub vars: Vec<String>,
}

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
    pub namespaces: Vec<DomainNamespaceEntry>,
    pub wcag: WcagMatrixSummary,
    pub component_count: usize,
    pub contract_md: String,
    pub manifest_json: String,
}

/// Computes all deterministic artifacts, SHA-256 digests, optional namespaces, and 16x11 WCAG summary.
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
        namespaces: parse_namespaces(&manifest_json),
        wcag: verify_all_builtin_wcag(),
        component_count: canonical_components().len(),
        contract_md,
        manifest_json,
    }
}

/// Cheaply cloned, pointer-compared handle to the process-cached [`LiveContractSnapshot`].
#[derive(Debug, Clone)]
pub struct SharedContractSnapshot(Arc<LiveContractSnapshot>);

impl Deref for SharedContractSnapshot {
    type Target = LiveContractSnapshot;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl PartialEq for SharedContractSnapshot {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Returns the cached read-only contract snapshot (computed at most once per process).
pub(crate) fn shared_live_contract_snapshot() -> SharedContractSnapshot {
    static SNAPSHOT: OnceLock<Arc<LiveContractSnapshot>> = OnceLock::new();
    SharedContractSnapshot(Arc::clone(
        SNAPSHOT.get_or_init(|| Arc::new(build_live_contract_snapshot())),
    ))
}

/// Truncates `content` to at most `max_lines` lines for inline read-only textarea previews.
#[must_use]
pub fn artifact_excerpt(content: &str, max_lines: usize) -> String {
    let mut out = String::new();
    let mut total = 0usize;
    let mut kept = 0usize;
    for line in content.lines() {
        total += 1;
        if kept < max_lines {
            if kept > 0 {
                out.push('\n');
            }
            out.push_str(line);
            kept += 1;
        }
    }
    if total <= max_lines {
        return content.to_string();
    }
    let _ = write!(
        out,
        "\n... ({} more lines; use Copy Full to copy entire artifact)",
        total - max_lines
    );
    out
}

/// Formats a `sha256sum`-style digest manifest covering all generated artifacts.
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

fn parse_namespaces(manifest_json: &str) -> Vec<DomainNamespaceEntry> {
    let parsed: Option<Value> = serde_json::from_str(manifest_json).ok();
    let Some(ns_obj) = parsed
        .as_ref()
        .and_then(|v| v.get("allowlisted_domain_namespaces"))
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    ns_obj
        .iter()
        .map(|(namespace_id, value)| {
            let vars = value
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let description = match namespace_id.as_str() {
                "market" => "Optional SeriesNamespace::Market chart series CSS aliases.",
                "telemetry" => "Optional SeriesNamespace::Telemetry chart series CSS aliases.",
                _ => "Optional alias namespace declared in manifest.json.",
            }
            .to_string();
            DomainNamespaceEntry {
                namespace_id: namespace_id.clone(),
                description,
                vars,
            }
        })
        .collect()
}
