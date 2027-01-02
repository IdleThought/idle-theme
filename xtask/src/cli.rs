//! Clap command definitions and dispatch for `cargo xtask`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use idle_theme_check::FixOptions;

use crate::audit::AuditOptions;
use crate::publish::{self, BumpKind, PublishOptions};
use crate::sweep_target::{self, SweepOptions};
use crate::{TaskResult, audit, check, export, release, release_exe};

/// Output format for lint and consumer-audit commands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum ReportFormat {
    /// Human-readable text diagnostics.
    #[default]
    Text,
    /// Structured JSON report for AI agents and CI tooling.
    Json,
}

/// Top-level CLI arguments for `cargo xtask`.
#[derive(Debug, Parser)]
#[command(
    name = "xtask",
    version,
    about = "Workspace automation CLI for idle-theme"
)]
pub struct Cli {
    /// Automation subcommand to execute.
    #[command(subcommand)]
    pub command: Command,
}

/// Supported `cargo xtask` subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run the full 10-step workspace acceptance gate.
    Check {
        /// Pass --offline to child cargo commands.
        #[arg(long)]
        offline: bool,
    },
    /// Run idle-theme-check (IT001-IT022) against a repository root.
    Lint {
        /// Repository root directory to scan.
        #[arg(long, alias = "path", default_value = ".")]
        root: PathBuf,
        /// Optional explicit config path.
        #[arg(long)]
        config: Option<PathBuf>,
        /// Output format (`text` or `json`).
        #[arg(long, value_enum, default_value_t = ReportFormat::Text)]
        format: ReportFormat,
        /// Emit structured JSON report instead of text (shorthand for `--format json`).
        #[arg(long)]
        json: bool,
        /// Apply safe, lossless auto-repairs (IT009, IT011, IT016, IT018, IT019).
        #[arg(long)]
        fix: bool,
        /// Preview planned repairs without writing files.
        #[arg(long)]
        dry_run: bool,
        /// Enable gated unsafe repairs (IT002 dimensions, IT021 selector rewrites).
        #[arg(long)]
        unsafe_fixes: bool,
    },
    /// Audit consumer repositories in-process without running sibling Cargo builds.
    #[command(alias = "consumer-check")]
    AuditConsumers {
        /// Explicit repository path(s) to audit (overrides --consumers-file when set).
        #[arg(long)]
        repo: Vec<PathBuf>,
        /// Path to the local consumers TOML manifest.
        #[arg(
            long,
            default_value = crate::publish_consumers::DEFAULT_CONSUMERS_FILE
        )]
        consumers_file: PathBuf,
        /// Filter audited repositories by name (repeatable).
        #[arg(long)]
        only: Vec<String>,
        /// Output format (`text` or `json`).
        #[arg(long, value_enum, default_value_t = ReportFormat::Text)]
        format: ReportFormat,
        /// Emit structured JSON report instead of text (shorthand for `--format json`).
        #[arg(long)]
        json: bool,
        /// Apply safe, lossless auto-repairs (IT009, IT011, IT016, IT018, IT019).
        #[arg(long)]
        fix: bool,
        /// Preview planned repairs without writing files.
        #[arg(long)]
        dry_run: bool,
        /// Enable gated unsafe repairs (IT002 dimensions, IT021 selector rewrites).
        #[arg(long)]
        unsafe_fixes: bool,
        /// Also verify byte-for-byte ai/ contract parity.
        #[arg(long)]
        check_ai_contract: bool,
    },
    /// Audit Cargo.toml drift and Cargo.lock duplicates/skew across repositories.
    #[command(alias = "deps-audit")]
    AuditDeps(crate::audit_deps::AuditDepsArgs),
    /// Regenerate (or verify) ai/AI_UI_CONTRACT.md and ai/manifest.json.
    ExportContract {
        /// Output directory for AI contract artifacts.
        #[arg(long, alias = "out-dir", default_value = "ai")]
        out: PathBuf,
        /// Verify existing files match freshly generated output without writing.
        #[arg(long)]
        check: bool,
    },
    /// Regenerate (or verify) deterministic TypeScript/CSS bridge artifacts.
    ExportTs {
        /// Output directory for TS/CSS bridge artifacts.
        #[arg(long, alias = "out-dir", default_value = "ts")]
        out: PathBuf,
        /// Verify existing files match freshly generated output without writing.
        #[arg(long)]
        check: bool,
        /// Append legacy_aliases.css into idle-theme.css (Phase 4 Stage A).
        #[arg(long)]
        legacy_aliases: bool,
    },
    /// Verify byte-for-byte SHA-256 equality for all 8 generated ai/ and ts/ files.
    VerifyDeterminism {
        /// Directory containing AI contract files.
        #[arg(long, default_value = "ai")]
        ai_dir: PathBuf,
        /// Directory containing TS/CSS bridge files.
        #[arg(long, default_value = "ts")]
        ts_dir: PathBuf,
    },
    /// Verify the 16x11 WCAG 2.1 AA/AAA contrast matrix.
    VerifyWcag,
    /// Read-only release readiness check, SemVer check, and manual tag checklist.
    #[command(alias = "release")]
    ReleasePrep {
        /// Optional target SemVer version (e.g. 0.2.0).
        #[arg(long)]
        version: Option<String>,
        /// Explicit dry-run flag (release-prep is always read-only).
        #[arg(long)]
        dry_run: bool,
        /// Optional positional target SemVer version (e.g. 0.2.0).
        version_pos: Option<String>,
    },
    /// Update workspace.package.version in root Cargo.toml (SemVer validated).
    Bump {
        /// New SemVer version (e.g. 0.2.0).
        version: String,
        /// Validate and preview the bump without writing Cargo.toml.
        #[arg(long)]
        dry_run: bool,
    },
    /// Bump version, export ai/ + ts/, run 10/10 check, commit/tag/push, and upgrade consumers.
    Publish {
        /// SemVer bump level (defaults to patch when --version is omitted).
        #[arg(long, value_enum, conflicts_with = "version")]
        bump: Option<BumpKind>,
        /// Explicit target SemVer version (e.g. 0.2.0).
        #[arg(long, conflicts_with = "bump")]
        version: Option<String>,
        /// Custom git commit message (defaults to "release: v<target>").
        #[arg(long)]
        message: Option<String>,
        /// Upgrade clean migrated consumer repos from the local consumers manifest.
        #[arg(long)]
        upgrade_consumers: bool,
        /// Path to the local consumers TOML manifest.
        #[arg(
            long,
            default_value = crate::publish_consumers::DEFAULT_CONSUMERS_FILE
        )]
        consumers_file: PathBuf,
        /// Run preflight and consumer inspection without modifying files or git state.
        #[arg(long)]
        dry_run: bool,
        /// Commit and tag locally without pushing or upgrading consumers.
        #[arg(long)]
        no_push: bool,
    },
    /// Prune target/ build artifacts (default <= 3 GiB / 2d; --all wipes to ~0 GiB).
    SweepTarget {
        /// Preview deletions without removing any files or directories.
        #[arg(long)]
        dry_run: bool,
        /// Maximum age in days for evictable build hashes and incremental sessions.
        #[arg(long, default_value_t = sweep_target::DEFAULT_MAX_AGE_DAYS)]
        max_age_days: u64,
        /// Maximum target/ size budget in GiB for active development.
        #[arg(long, default_value_t = sweep_target::DEFAULT_MAX_GB)]
        max_gb: u64,
        /// Wipe everything under target/ except the running xtask executable.
        #[arg(long)]
        all: bool,
    },
    /// Build release app, verify 0 loose DLLs, stage runnable-executable/, and clean target/.
    PackageRelease {
        /// Keep <= 3 GiB / 2d warm target/debug/ cache instead of wiping target/ to ~0 GiB.
        #[arg(long, conflicts_with = "clean_all")]
        keep_debug: bool,
        /// Explicit alias for the default full ~0 GiB target/ wipe after staging.
        #[arg(long, conflicts_with = "keep_debug")]
        clean_all: bool,
    },
    /// Launch the packaged executable from runnable-executable/ without invoking Cargo.
    RunRelease,
}

/// Parses CLI arguments from an arbitrary iterator (used by tests).
pub fn parse_from<I, T>(args: I) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    Cli::try_parse_from(args)
}

/// Resolves optional `--version` and positional version arguments for `release-prep`.
pub fn resolve_release_version<'a>(
    flag: Option<&'a str>,
    pos: Option<&'a str>,
) -> TaskResult<Option<&'a str>> {
    match (flag, pos) {
        (Some(a), Some(b)) if a != b => Err(format!(
            "conflicting versions supplied to release-prep: --version {a} vs positional {b}"
        )),
        (Some(a), _) => Ok(Some(a)),
        (None, Some(b)) => Ok(Some(b)),
        (None, None) => Ok(None),
    }
}

/// Parses process arguments, executes the selected command, and maps errors to exit status.
pub fn run() -> ExitCode {
    let cli = Cli::parse();
    let root = crate::workspace_root();
    match dispatch(cli.command, &root) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("[FAIL] {err}");
            ExitCode::FAILURE
        }
    }
}

/// Dispatches a parsed `Command` against `ws_root`.
pub fn dispatch(command: Command, ws_root: &Path) -> TaskResult<bool> {
    match command {
        Command::Check { offline } => check::run_check(ws_root, offline),
        Command::Lint {
            root,
            config,
            format,
            json,
            fix,
            dry_run,
            unsafe_fixes,
        } => {
            let as_json = json || matches!(format, ReportFormat::Json);
            let opts = FixOptions::from_flags(fix, unsafe_fixes, dry_run);
            export::run_lint_cmd(ws_root, &root, config.as_deref(), as_json, opts)
        }
        Command::AuditConsumers {
            repo,
            consumers_file,
            only,
            format,
            json,
            fix,
            dry_run,
            unsafe_fixes,
            check_ai_contract,
        } => {
            let as_json = json || matches!(format, ReportFormat::Json);
            let opts = AuditOptions {
                repos: repo,
                consumers_file,
                only,
                json: as_json,
                fix_options: FixOptions::from_flags(fix, unsafe_fixes, dry_run),
                check_ai_contract,
            };
            audit::run_audit_consumers(ws_root, &opts)
        }
        Command::AuditDeps(args) => crate::audit_deps::run_audit_deps(ws_root, &args),
        Command::ExportContract { out, check } => export::run_export_contract(ws_root, &out, check),
        Command::ExportTs {
            out,
            check,
            legacy_aliases,
        } => export::run_export_ts(ws_root, &out, check, legacy_aliases),
        Command::VerifyDeterminism { ai_dir, ts_dir } => {
            export::run_verify_determinism(ws_root, &ai_dir, &ts_dir)
        }
        Command::VerifyWcag => export::run_verify_wcag(),
        Command::ReleasePrep {
            version,
            dry_run,
            version_pos,
        } => {
            let target = resolve_release_version(version.as_deref(), version_pos.as_deref())?;
            release::run_release_prep(ws_root, target, dry_run)
        }
        Command::Bump { version, dry_run } => release::run_bump(ws_root, &version, dry_run),
        Command::Publish {
            bump,
            version,
            message,
            upgrade_consumers,
            consumers_file,
            dry_run,
            no_push,
        } => publish::run_publish(
            ws_root,
            &PublishOptions {
                bump,
                version,
                message,
                upgrade_consumers,
                consumers_file,
                dry_run,
                no_push,
            },
        ),
        Command::SweepTarget {
            dry_run,
            max_age_days,
            max_gb,
            all,
        } => sweep_target::run_with_options(
            ws_root,
            &SweepOptions {
                dry_run,
                max_age_days,
                max_gb,
                all,
            },
        )
        .map(|()| true),
        Command::PackageRelease {
            keep_debug,
            clean_all: _,
        } => release_exe::run_package_release(ws_root, keep_debug).map(|()| true),
        Command::RunRelease => release_exe::run_release(ws_root).map(|()| true),
    }
}
