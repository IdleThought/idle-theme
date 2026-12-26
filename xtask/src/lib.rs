//! Pure-Rust workspace automation library backing `cargo xtask`.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

pub mod check;
pub mod cli;
pub mod export;
pub mod hygiene;
pub mod publish;
pub mod publish_consumers;
pub mod publish_manifest;
pub mod purity;
pub mod release;

#[cfg(test)]
mod publish_tests;
#[cfg(test)]
mod xtask_tests;

/// Shared fallible result type used across `xtask` subcommands.
pub type TaskResult<T> = Result<T, String>;

/// Resolves the `idle-theme` workspace root directory from `CARGO_MANIFEST_DIR`.
#[must_use]
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}
