//! Text and JSON formatters for `FleetDepsAuditReport`.

use core::fmt::Write as _;

use crate::cargo_deps::fleet::{FleetDepsAuditReport, FleetDriftKind, FleetLockKind};
use crate::model::CheckError;

impl FleetDepsAuditReport {
    /// Formats a concise deterministic human-readable fleet report.
    #[must_use]
    pub fn format_text(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "Fleet Cargo dep audit: {} checked, {} skipped, {} manifest drifts, {} lockfile multi-major dups, {} IT022 errors, {} IT022 warnings.",
            self.repos_checked,
            self.repos_skipped,
            self.manifest_drift_count,
            self.lockfile_multi_major_count,
            self.it022_error_count,
            self.it022_warning_count
        );
        for td in &self.toolchain_drift {
            let parts: Vec<String> = td
                .values
                .iter()
                .map(|(v, rs)| format!("{v}=[{}]", rs.join(",")))
                .collect();
            let _ = writeln!(out, "  [TOOLCHAIN] {}: {}", td.field, parts.join(" vs "));
        }
        if let Some(tag) = &self.idle_theme_tag_drift {
            let exp = tag.expected_tag.as_deref().unwrap_or("-");
            let parts: Vec<String> = tag
                .by_repo
                .iter()
                .map(|(r, ts)| format!("{r}=[{}]", ts.join(",")))
                .collect();
            let _ = writeln!(out, "  [TAG DRIFT] expected={exp}: {}", parts.join(", "));
        }
        for dd in &self.dep_drift {
            let tag = match dd.kind {
                FleetDriftKind::MajorDrift => "MAJOR",
                FleetDriftKind::SpecSkew => "SKEW",
            };
            let parts: Vec<String> = dd
                .versions_by_repo
                .iter()
                .map(|(r, vs)| format!("{r}={}", vs.join("/")))
                .collect();
            let _ = writeln!(out, "  [{tag}] {}: {}", dd.crate_name, parts.join(", "));
        }
        for lf in &self.lockfile_findings {
            let tag = match lf.kind {
                FleetLockKind::MultiMajor => "LOCK-MULTI",
                FleetLockKind::PatchSkew => "LOCK-PATCH",
            };
            let _ = writeln!(
                out,
                "  [{tag}] {}: {} = [{}]",
                lf.repo,
                lf.crate_name,
                lf.versions.join(", ")
            );
        }
        for cs in &self.cross_repo_lock_skew {
            let parts: Vec<String> = cs
                .versions_by_repo
                .iter()
                .map(|(r, vs)| format!("{r}=[{}]", vs.join(",")))
                .collect();
            let _ = writeln!(out, "  [LOCK-SKEW] {}: {}", cs.crate_name, parts.join(", "));
        }
        out
    }

    /// Formats the fleet audit report as pretty JSON with trailing LF.
    pub fn to_json_pretty(&self) -> Result<String, CheckError> {
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        Ok(json)
    }
}
