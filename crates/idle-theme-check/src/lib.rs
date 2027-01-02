//! Deterministic UI guardrail linter (`IT001`-`IT023`), AI contract exporter, and TS bridge.

#![forbid(unsafe_code)]

pub mod advice;
mod advice_rules;
pub mod cargo_deps;
pub mod component_meta;
mod component_meta_ext;
mod component_meta_wave2;
mod component_meta_wave3;
mod component_meta_wave4;
pub mod config;
pub mod contract;
mod contract_md;
pub mod determinism;
pub mod export_ts;
mod export_ts_context_menu;
mod export_ts_context_menu_dom;
mod export_ts_icons;
mod export_ts_overlay_geom;
mod export_ts_primitives;
mod export_ts_primitives_ext;
mod export_ts_primitives_hotkey;
mod export_ts_primitives_overlay;
mod export_ts_primitives_signal;
mod export_ts_primitives_slider;
mod export_ts_tooltip;
pub mod fix;
pub mod glob;
pub mod hash;
mod lint_advisory;
mod lint_advisory_matchers;
mod lint_advisory_suppress;
mod lint_reuse;
pub mod model;
pub mod rules;
pub mod scan;

pub use advice::{RuleMetadata, rule_metadata};
pub use cargo_deps::{CargoDepsConfig, CargoLockCheckMode};
pub use component_meta::{ComponentSpec, canonical_components};
pub use config::{
    FALLBACK_CONFIG_FILE, LegacyStage, LintConfig, MaxLinesConfig, PRIMARY_CONFIG_FILE,
    RuleSeverityOverride, discover_config_path,
};
pub use contract::{
    canonicalize_json_value, export_contract, render_contract_files, verify_contract_files,
};
pub use determinism::{verify_all_builtin_wcag, verify_determinism};
pub use export_ts::{export_ts_bridge, render_ts_files};
pub use fix::{FixChange, FixMode, FixOptions, FixSafety, FixSummary, run_lint_with_fixes};
pub use hash::{sha256_bytes, sha256_hex};
pub use model::{
    CheckError, DeterminismReport, DeterminismStatus, FileHashEntry, LintReport, LintRuleId,
    Severity, Violation, WcagMatrixSummary,
};
pub use rules::run_lint;
pub use rules::ui_a11y::{BANNED_UNICODE_CHARS, CANONICAL_BUTTON_CLASSES};
