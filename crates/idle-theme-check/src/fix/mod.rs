//! Deterministic auto-repair engine supporting lossless `--fix` and gated `--unsafe-fixes`.

mod code_fix;
mod css_fix;
mod css_fix_rules;
mod engine;
pub(crate) mod mappings;
mod text_fix;
pub mod types;

pub use engine::run_lint_with_fixes;
pub use types::{FixChange, FixMode, FixOptions, FixSafety, FixSummary};
