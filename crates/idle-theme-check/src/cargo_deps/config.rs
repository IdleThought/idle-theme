//! `[cargo_deps]` configuration schema and validation for guardrail rule `IT022`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::cargo_deps::semver::parse_version_req;
use crate::model::CheckError;

/// Mode controlling `Cargo.lock` duplicate / skew checks under `IT022`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CargoLockCheckMode {
    /// Do not check `Cargo.lock` duplicates or skew (default).
    #[default]
    #[serde(alias = "allow", alias = "ignore")]
    Off,
    /// Emit non-blocking warnings for `Cargo.lock` multi-major duplicates (and optional patch skew).
    #[serde(alias = "warning")]
    Warn,
    /// Emit errors for `Cargo.lock` multi-major duplicates (and optional patch skew).
    Error,
}

/// Configurable policy loaded from `[cargo_deps]` in `.idle-theme-check.toml`.
///
/// Unconfigured consumer repositories remain inactive (zero `IT022` diagnostics)
/// until `enabled = true` or at least one policy field is explicitly set.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CargoDepsConfig {
    /// Explicit on/off override; `None` activates automatically when any policy field is set.
    pub enabled: Option<bool>,
    /// Required Rust edition across workspace and member manifests (e.g. `"2024"`).
    pub edition: Option<String>,
    /// Required `rust-version` MSRV across workspace and member manifests (e.g. `"1.95"`).
    pub rust_version: Option<String>,
    /// Required Cargo workspace resolver (e.g. `"3"`).
    pub resolver: Option<String>,
    /// Require member dependencies declared in `[workspace.dependencies]` to use `workspace = true`.
    pub require_workspace_inheritance: bool,
    /// Required git tag on external `idle-theme-*` dependencies (e.g. `"v0.2.7"`).
    pub idle_theme_tag: Option<String>,
    /// Require all external `idle-theme-*` git dependencies to share a single tag.
    pub require_consistent_idle_theme_tag: bool,
    /// Forbid external `idle-theme-*` `path = ...` dependencies outside the `idle-theme` workspace.
    pub forbid_idle_theme_path_dep: bool,
    /// Exact or prefix-pinned crate version requirements (`crate = "0.7"` or `"=0.7.10"`).
    pub pinned_versions: BTreeMap<String, String>,
    /// Minimum crate version requirements (`crate = "0.13.0"`).
    pub min_versions: BTreeMap<String, String>,
    /// Member dependency names exempt from `require_workspace_inheritance`.
    pub allow_non_workspace_deps: Vec<String>,
    /// `Cargo.lock` duplicate/skew check severity mode (`off | warn | error`).
    pub check_lockfile: CargoLockCheckMode,
    /// Also report same-compatibility-track patch skew in `Cargo.lock`.
    pub report_lock_patch_skew: bool,
    /// Crate names ignored during `Cargo.lock` duplicate/skew checks.
    pub ignore_lock_duplicates: Vec<String>,
}

impl CargoDepsConfig {
    /// Returns `true` when `IT022` checks should execute for the current repository.
    #[must_use]
    pub fn is_active(&self) -> bool {
        if self.enabled == Some(false) {
            return false;
        }
        if self.enabled == Some(true) {
            return true;
        }
        self.edition.is_some()
            || self.rust_version.is_some()
            || self.resolver.is_some()
            || self.require_workspace_inheritance
            || self.idle_theme_tag.is_some()
            || self.require_consistent_idle_theme_tag
            || self.forbid_idle_theme_path_dep
            || !self.pinned_versions.is_empty()
            || !self.min_versions.is_empty()
            || self.check_lockfile != CargoLockCheckMode::Off
    }

    /// Validates configured version requirements and tag strings.
    pub fn validate(&self) -> Result<(), CheckError> {
        if let Some(tag) = &self.idle_theme_tag
            && tag.trim().is_empty()
        {
            return Err(CheckError::InvalidConfig {
                field: "cargo_deps.idle_theme_tag".to_string(),
                message: "must not be empty".to_string(),
            });
        }
        for (name, req) in &self.pinned_versions {
            if parse_version_req(req).is_none() {
                return Err(CheckError::InvalidConfig {
                    field: format!("cargo_deps.pinned_versions.{name}"),
                    message: format!("invalid version requirement '{req}'"),
                });
            }
        }
        for (name, req) in &self.min_versions {
            if parse_version_req(req).is_none() {
                return Err(CheckError::InvalidConfig {
                    field: format!("cargo_deps.min_versions.{name}"),
                    message: format!("invalid minimum version '{req}'"),
                });
            }
        }
        Ok(())
    }

    /// Returns `true` when `crate_name` is exempt from `require_workspace_inheritance`.
    #[must_use]
    pub fn is_non_workspace_allowed(&self, crate_name: &str) -> bool {
        self.allow_non_workspace_deps
            .iter()
            .any(|allowed| allowed == crate_name)
    }

    /// Returns `true` when `crate_name` is ignored during `Cargo.lock` duplicate checks.
    #[must_use]
    pub fn is_lock_dup_ignored(&self, crate_name: &str) -> bool {
        self.ignore_lock_duplicates
            .iter()
            .any(|ignored| ignored == crate_name)
    }
}
