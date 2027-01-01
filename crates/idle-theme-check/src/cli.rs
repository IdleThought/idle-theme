//! Clap CLI implementation for the `idle-theme-check` binary.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use idle_theme_check::{
    FixOptions, LintConfig, export_contract, export_ts_bridge, run_lint_with_fixes,
    verify_all_builtin_wcag, verify_determinism,
};

#[derive(Debug, Parser)]
#[command(
    name = "idle-theme-check",
    version,
    about = "UI guardrail linter and contract/TS exporter for idle-theme"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Scan repository files against IT001-IT021 guardrail rules.
    #[command(alias = "lint")]
    Check {
        /// Repository root directory to scan.
        #[arg(long, alias = "path", default_value = ".")]
        root: PathBuf,
        /// Optional explicit config path (defaults to .idle-theme-check.toml or idle-theme-check.toml).
        #[arg(long)]
        config: Option<PathBuf>,
        /// Diagnostic output format.
        #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Apply safe, lossless auto-repairs (IT009, IT011, IT016, IT018, IT019).
        #[arg(long)]
        fix: bool,
        /// Preview planned repairs without modifying files on disk.
        #[arg(long)]
        dry_run: bool,
        /// Enable gated unsafe repairs (IT002 dimensions, IT021 selector rewrites).
        #[arg(long)]
        unsafe_fixes: bool,
    },
    /// Emit ai/AI_UI_CONTRACT.md and ai/manifest.json deterministically.
    ExportContract {
        /// Output directory for AI contract artifacts.
        #[arg(long, alias = "out", default_value = "ai")]
        out_dir: PathBuf,
        /// Verify existing files match freshly generated output without writing.
        #[arg(long)]
        check: bool,
    },
    /// Emit deterministic zero-Node TypeScript and CSS bridge files under ts/.
    ExportTs {
        /// Output directory for TS/CSS bridge artifacts.
        #[arg(long, alias = "out", default_value = "ts")]
        out_dir: PathBuf,
        /// Verify existing files match freshly generated output without writing.
        #[arg(long)]
        check: bool,
        /// Append legacy_aliases.css into idle-theme.css (Phase 4 Stage A).
        #[arg(long)]
        legacy_aliases: bool,
    },
    /// Regenerate ai/ and ts/ in memory twice and verify SHA-256 equality against disk.
    VerifyDeterminism {
        /// Directory containing AI contract files.
        #[arg(long, default_value = "ai")]
        ai_dir: PathBuf,
        /// Directory containing TS/CSS bridge files.
        #[arg(long, default_value = "ts")]
        ts_dir: PathBuf,
    },
    /// Verify WCAG 2.1 contrast compliance across all 16 built-in themes and 11 swatches.
    VerifyWcag,
}

pub fn run() -> ExitCode {
    let cli = Cli::parse();
    match dispatch(cli.command) {
        Ok(ok) if ok => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(cmd: Command) -> Result<bool, idle_theme_check::CheckError> {
    match cmd {
        Command::Check {
            root,
            config,
            format,
            fix,
            dry_run,
            unsafe_fixes,
        } => {
            let cfg = LintConfig::load_for_root(&root, config.as_deref())?;
            let opts = FixOptions::from_flags(fix, unsafe_fixes, dry_run);
            let report = run_lint_with_fixes(&root, &cfg, opts)?;
            match format {
                OutputFormat::Text => print!("{}", report.format_text()),
                OutputFormat::Json => print!("{}", report.to_json_pretty()?),
            }
            Ok(!report.has_errors())
        }
        Command::ExportContract { out_dir, check } => {
            let entries = export_contract(&out_dir, check)?;
            for entry in entries {
                println!("{:?} {}  {}", entry.status, entry.sha256, entry.path);
            }
            Ok(true)
        }
        Command::ExportTs {
            out_dir,
            check,
            legacy_aliases,
        } => {
            let entries = export_ts_bridge(&out_dir, legacy_aliases, check)?;
            for entry in entries {
                println!("{:?} {}  {}", entry.status, entry.sha256, entry.path);
            }
            Ok(true)
        }
        Command::VerifyDeterminism { ai_dir, ts_dir } => {
            let report = verify_determinism(&ai_dir, &ts_dir)?;
            for entry in &report.entries {
                println!("{:?} {}  {}", entry.status, entry.sha256, entry.path);
            }
            if report.ok {
                println!(
                    "Determinism verified: {} files match byte-for-byte.",
                    report.entries.len()
                );
            } else {
                eprintln!("Determinism check failed: one or more files drifted or are missing.");
            }
            Ok(report.ok)
        }
        Command::VerifyWcag => {
            let summary = verify_all_builtin_wcag();
            println!(
                "WCAG matrix ({} themes x {} swatches): theme min={:.2}:1 max={:.2}:1, swatch min={:.2}:1 max={:.2}:1",
                summary.themes_checked,
                summary.swatches_checked,
                summary.min_theme_ratio,
                summary.max_theme_ratio,
                summary.min_swatch_ratio,
                summary.max_swatch_ratio
            );
            for failure in &summary.failures {
                eprintln!("FAIL: {failure}");
            }
            Ok(summary.failures.is_empty())
        }
    }
}
