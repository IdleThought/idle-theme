//! Guardrail rule registry, shared context, and deterministic lint orchestrator.

pub(crate) mod runner;
pub mod safety_arch;
pub mod tokens;
pub mod tokens_checks;
pub mod ui_a11y;
pub mod ui_standards;
mod ui_theme_toggle;
pub mod ui_unicode;
pub mod urls_paths;

pub(crate) use runner::RuleContext;
pub use runner::run_lint;
