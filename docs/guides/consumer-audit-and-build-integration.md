# Consumer Audit & Build Integration Guide

Decoupled CLI, thin wrapper scripts, build-cycle integration layers, optional IDE run-configuration triggers, and the pre-`v0.2.7` non-destructive consumer audit baseline for `idle-theme` (`IT001`-`IT021`). Zero dependency on `.run/*.xml` or `.idea/runConfigurations/*.xml` IDE files.

## 1. Standalone CLI, Thin Wrapper Scripts & Auto-Fix Boundary

Pure-Rust `idle-theme-check` and `cargo xtask` are the single source of truth. Run checks directly or through the thin wrappers under `scripts/`:

- **Windows (PowerShell 5.1+):**
  ```powershell
  .\scripts\check-theme.ps1 --root . --format json
  .\scripts\check-theme.ps1 --root ../<repo> --fix --dry-run
  .\scripts\check-theme.ps1 audit-consumers --repo . --format json
  ```
- **POSIX (`sh`):**
  ```sh
  ./scripts/check-theme.sh --root . --format json
  ./scripts/check-theme.sh --root ../<repo> --fix --dry-run
  ./scripts/check-theme.sh audit-consumers --repo . --format json
  ```

Wrapper resolution order:
1. `audit-consumers` / `consumer-check` delegates to `cargo run --quiet --manifest-path <root>/Cargo.toml --package xtask -- ...`.
2. Standard lint/fix invocations check `$IDLE_THEME_CHECK_BIN`, then `idle-theme-check` on `PATH`, then `cargo run --quiet --package idle-theme-check -- check ...`, and finally fall back to `cargo xtask check-theme`.

### Auto-Fix Safety Boundary

| Flag | Behavior | Rules Covered |
| :--- | :--- | :--- |
| *(default)* | Read-only audit (`text` or `json` schema v2) | `IT001`-`IT021` |
| `--fix` | Safe, lossless repairs only | `IT009` (var refs), `IT011` (BOM/LF), `IT016` (`data-it-*`), `IT018` (focus outline), `IT019` (logical CSS) |
| `--fix --dry-run` | Preview planned safe repairs without writing files | Same as `--fix` |
| `--fix --unsafe-fixes` | Adds gated heuristic/selector repairs (always preview with `--dry-run` first) | Above + `IT002` (dimension tokens), `IT021` (`:not(:focus-visible)` guards) |

### Fleet Consumer Audit (`cargo xtask audit-consumers`)

Runs in-process across multiple repos without invoking sibling `cargo build` jobs (alias: `consumer-check`). Defaults to the gitignored `.idle-theme-consumers.local.toml` manifest and never prints local absolute filesystem paths in JSON output:

```powershell
cargo xtask audit-consumers --format json
cargo xtask audit-consumers --consumers-file .idle-theme-consumers.local.toml --format json
cargo xtask audit-consumers --repo ../idle-resource --check-ai-contract --format json
cargo xtask audit-consumers --only idle-market --fix --dry-run --format json
```

## 2. Build-Cycle Integration Matrix (Decoupled from IDE Run Configs)

Sibling repositories can enforce `idle-theme` across four independent build-cycle layers without coupling builds or CI to IDE run configurations:

1. **`cargo xtask check-theme` (Primary CLI / CI Gate):** Already wired in all 5 sibling repos via the `idle-theme-check` library API.
2. **`cargo test --workspace` Regression Guard:** Every sibling repo embeds a unit test inside its `xtask` theme module verifying `ai/` (+ `ts/` in `idle-sync`) byte-for-byte parity and strict `IT001`-`IT021` lint during normal workspace test runs.
3. **Optional Compile-Time `build.rs` (`--features theme-guardrails`):** Opt-in feature gate for compile-time enforcement during `cargo check` / `cargo build` (keep default off so regular incremental builds stay fast).
4. **Zero-Build Fleet Audits (`cargo xtask audit-consumers` / `scripts/check-theme.{ps1,sh}`):** Run from `idle-theme` across all sibling repos without invoking Cargo inside consumer workspaces.

### Sibling `xtask` Integration Map

| Repository | `xtask` Theme Module | Parity Checks | Test-Suite Hook | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `idle-market` | `xtask/src/check_theme.rs` | `ai/` (`export_contract(..., true)`) | `strict_theme_guardrails_and_ai_contract_pass` | Requires `legacy_stage = Strict`; fails on errors, prints warnings. |
| `idle-orchestration` | `crates/xtask/src/check_theme.rs` | `ai/` (`export_contract(..., true)`) | `strict_theme_guardrails_and_ai_contract_pass` | Workspace member at `crates/xtask`; fails on errors **and** warnings; also offers `export-contract` and `check`. |
| `idle-resource` | `xtask/src/check_theme.rs` | `ai/` (`export_contract(..., true)`) | `theme_guardrails_and_ai_contract_pass` | Requires `legacy_stage = Strict`; fails on errors, prints warnings. |
| `idle-sim-craft` | `xtask/src/check_theme.rs` | `ai/` (`export_contract(..., true)`) | `stage2_strict_theme_guardrails_and_ai_contract_pass` | Requires `legacy_stage = Strict`; fails on errors, prints warnings. |
| `idle-sync` | `xtask/src/theme.rs` | `ai/` + 9-file `ts/` bridge (`export_ts_bridge`) | `sync_and_check_theme_parity_pass_on_workspace` | Requires `legacy_stage = Strict` and `legacy_aliases = false`; exposes `sync-theme` for regenerating `apps/idle-sync-desktop/ui/src/theme/`. |

### Optional `v0.2.7` Upgrade Snippet for Consumer `xtask`

Consumers that want their own `cargo xtask check-theme` to forward `--format json`, `--fix`, `--dry-run`, and `--unsafe-fixes` can switch from `run_lint` to `run_lint_with_fixes` after bumping to `v0.2.7`:

```rust
use idle_theme_check::{FixOptions, LintConfig, run_lint_with_fixes};

let fix_opts = FixOptions::from_flags(fix, unsafe_fixes, dry_run);
let config = LintConfig::load_for_root(repo_root, None)?;
let report = run_lint_with_fixes(repo_root, &config, fix_opts)?;

if as_json {
    print!("{}", report.to_json_pretty()?);
} else {
    eprint!("{}", report.format_text());
}
if report.has_errors() {
    return Err("idle-theme-check reported errors".into());
}
```

### Optional Compile-Time `build.rs` & Cargo Feature Integration

Consumer repos that want compile-time enforcement during `cargo check` / `cargo build` can gate `idle-theme-check` behind an optional Cargo feature (recommended default off):

```toml
# In a consumer crate's Cargo.toml
[features]
default = []
theme-guardrails = ["dep:idle-theme-check"]

[build-dependencies]
idle-theme-check = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.2.7", default-features = false, optional = true }
```

```rust
// build.rs (only active with --features theme-guardrails)
fn main() {
    #[cfg(feature = "theme-guardrails")]
    {
        use std::path::Path;
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .unwrap_or_else(|| Path::new("."));
        println!("cargo:rerun-if-changed={}", root.join(".idle-theme-check.toml").display());
        println!("cargo:rerun-if-changed={}", root.join("assets/styles").display());
        let cfg = idle_theme_check::LintConfig::load_for_root(root, None)
            .unwrap_or_else(|e| panic!("failed to load theme config: {e}"));
        let report = idle_theme_check::run_lint(root, &cfg)
            .unwrap_or_else(|e| panic!("idle-theme-check failed: {e}"));
        if report.has_errors() {
            panic!("idle-theme guardrails failed:\n{}", report.format_text());
        }
    }
}
```

Keep `cargo xtask check-theme` as the primary CI/local gate so regular incremental builds stay fast; use `--features theme-guardrails` only when strict build-cycle enforcement is desired.

## 3. Optional IDE Run-Configuration Triggers (`.run/*.run.xml` & `.idea/runConfigurations/*.xml`)

IDE run configurations are strictly optional convenience launchers and are **never** a build, CI, or guardrail dependency. CLI users, CI pipelines, and AI agents always invoke `cargo xtask check-theme`, `cargo xtask audit-consumers`, `idle-theme-check`, or `scripts/check-theme.{ps1,sh}` directly.

### Current Coverage Across Sibling Repos

| Repository | IDE Run-Config Directory | Theme-Check Launcher Status |
| :--- | :--- | :--- |
| `idle-orchestration` | `.run/` | Already ships `.run/6_Check_Theme_Guardrails.run.xml` (`run --package xtask -- check-theme`). |
| `idle-market` | `.run/` | Optional addition: `.run/<N>_Check_Theme_Guardrails.run.xml` (`check-theme`). |
| `idle-sync` | `.run/` | Optional addition: `.run/<N>_Check_Theme_Guardrails.run.xml` (`check-theme`) and optional `sync-theme` launcher. |
| `idle-resource` | `.idea/runConfigurations/` | Currently runs `check-docs` in `7_Check_Docs_and_Guards.xml`; optional `check-theme` launcher. |
| `idle-sim-craft` | `.idea/runConfigurations/` | Currently runs `check-docs` in `14_Check_Docs.xml`; optional `check-theme` launcher. |

### IntelliJ IDEA 2026.3-Compliant Templates

Always set `buildProfileId="dev"`, use the built-in `run --package xtask -- <subcommand>` form (never a `.cargo/config.toml` alias like `xtask ...`), include `<method v="2" />`, escape XML entities (`&amp;`, `&lt;`), and keep files UTF-8 (no BOM) with LF line endings and a trailing newline.

**Sibling repo `check-theme` launcher (`.run/<N>_Check_Theme_Guardrails.run.xml` or `.idea/runConfigurations/<N>_Check_Theme_Guardrails.xml`):**

```xml
<component name="ProjectRunConfigurationManager">
  <configuration default="false" name="Check: idle-theme Guardrails" type="CargoCommandRunConfiguration" factoryName="Cargo Command">
    <option name="buildProfileId" value="dev" />
    <option name="command" value="run --package xtask -- check-theme" />
    <option name="workingDirectory" value="file://$PROJECT_DIR$" />
    <envs />
    <option name="emulateTerminal" value="true" />
    <option name="channel" value="DEFAULT" />
    <option name="requiredFeatures" value="true" />
    <option name="allFeatures" value="false" />
    <option name="withSudo" value="false" />
    <option name="buildTarget" value="REMOTE" />
    <option name="backtrace" value="SHORT" />
    <option name="isRedirectInput" value="false" />
    <option name="redirectInputPath" value="" />
    <method v="2" />
  </configuration>
</component>
```

**`idle-theme` fleet audit launcher (optional `.run/<N>_Audit_Consumers_JSON.run.xml`):**

```xml
<component name="ProjectRunConfigurationManager">
  <configuration default="false" name="Check: Audit Consumers (JSON)" type="CargoCommandRunConfiguration" factoryName="Cargo Command">
    <option name="buildProfileId" value="dev" />
    <option name="command" value="run --package xtask -- audit-consumers --format json" />
    <option name="workingDirectory" value="file://$PROJECT_DIR$" />
    <envs />
    <option name="emulateTerminal" value="true" />
    <option name="channel" value="DEFAULT" />
    <option name="requiredFeatures" value="true" />
    <option name="allFeatures" value="false" />
    <option name="withSudo" value="false" />
    <option name="buildTarget" value="REMOTE" />
    <option name="backtrace" value="SHORT" />
    <option name="isRedirectInput" value="false" />
    <option name="redirectInputPath" value="" />
    <method v="2" />
  </configuration>
</component>
```

## 4. Pre-`v0.2.7` Non-Destructive Consumer Audit Baseline & Remediation Matrix

Verified non-destructively from `idle-theme` using `cargo xtask audit-consumers` and `idle-theme-check check --format json` with zero Cargo builds and zero edits inside sibling repositories. All 5 sibling repos enforce `legacy_stage = "strict"` and `IT018`-`IT021 = "error"`.

- **Aggregate baseline:** `5` repos checked, `0` skipped, `781` files scanned, `0` errors, `0` warnings, `0` inline `idle-theme-allow:` suppressions, `0` planned safe `--fix` edits, `0` planned `--unsafe-fixes` edits.
- **Note on `--check-ai-contract`:** Reports `ai_drift` (`5/5`) solely because the sibling repos still vendor `v0.2.6` `ai/AI_UI_CONTRACT.md` and `ai/manifest.json` while `idle-theme` `main` includes the unreleased schema v2 / `--fix` contract updates destined for `v0.2.7`.

| Repository | Scanned Files | Errors / Warnings | Inline Allows | `ai/` Contract | `ts/` Bridge | Config / Remediation Notes |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| `idle-market` | `295` | `0 / 0` | `0` | Stale (`v0.2.6`) | N/A | `.idle-theme-check.toml` has CRLF line endings (normalize to LF manually); `9` `allow_long_files`, `rs = 900` cap, separate workspace parent directory (configured in `.idle-theme-consumers.local.toml`). |
| `idle-sync` | `200` | `0 / 0` | `0` | Stale (`v0.2.6`) | `9/9` SHA-256 match | Uses `allow_local_path_files = [".cargo/config.toml"]`; keep `apps/idle-sync-desktop/ui/src/theme/*` managed via `cargo xtask sync-theme` (`IT013`-`IT017` exempt generated bridge files). |
| `idle-resource` | `155` | `0 / 0` | `0` | Stale (`v0.2.6`) | N/A | Clean `xtask/src/check_theme.rs` enforcing `legacy_stage = "strict"` + `ai/` parity. |
| `idle-orchestration` | `69` | `0 / 0` | `0` | Stale (`v0.2.6`) | N/A | Clean `crates/xtask/src/check_theme.rs` failing on both errors and warnings; already has `.run/6_Check_Theme_Guardrails.run.xml`. |
| `idle-sim-craft` | `62` | `0 / 0` | `0` | Stale (`v0.2.6`) | N/A | `14` `allow_long_files`, domain allowlists (`domain_nikke.css`, `allow_vars`, `allow_var_prefixes`); safe `--fix` respects those allowlists automatically. |

### Categorized Remediation Plan

| Category | Count / Scope | Exact Action |
| :--- | :--- | :--- |
| **Safe `--fix`** | `0` items across all 5 repos | None needed today (`audit-consumers --fix --dry-run` reported `0` changes across all 5 repos). |
| **Gated `--unsafe-fixes`** | `0` items across all 5 repos | None needed today (`audit-consumers --fix --unsafe-fixes --dry-run` reported `0` changes across all 5 repos). |
| **Automated Step 4 Publish** | `5/5` repos (`ai/` drift + `v0.2.6` -> `v0.2.7` tag) | `cargo xtask publish --bump patch --upgrade-consumers` refreshes `ai/` (`copy_ai = true` for the 4 Dioxus apps; `cargo xtask sync-theme` + UI build for `idle-sync`) and bumps `Cargo.toml` tags from `v0.2.6` to `v0.2.7`. |
| **Manual Follow-Up Items** | Low-priority hygiene & optional DX | Normalize `idle-market/.idle-theme-check.toml` from CRLF to LF; optionally wire `v0.2.7` `--format json`/`--fix`/`--dry-run`/`--unsafe-fixes` flags into each sibling's `xtask check-theme`; optionally add `.run/` or `.idea/runConfigurations/` launchers where absent; continue paying down `allow_long_files` debt in `idle-sim-craft` (`14`) and `idle-market` (`9`). |

### Per-Repo CLI Command Sequence (Repeat for Each Sibling)

Replace `<idle-theme>` with the path to your `idle-theme` checkout and `<repo-root>` with each sibling repo root:

1. **Read-only JSON audit (zero mutations):**
   ```powershell
   cargo run --quiet --manifest-path <idle-theme>/Cargo.toml --package idle-theme-check -- check --root <repo-root> --format json
   ```
2. **Preview safe, lossless repairs (`IT009`, `IT011`, `IT016`, `IT018`, `IT019`):**
   ```powershell
   cargo run --quiet --manifest-path <idle-theme>/Cargo.toml --package idle-theme-check -- check --root <repo-root> --fix --dry-run --format json
   ```
3. **Apply safe repairs (after reviewing dry-run diff):**
   ```powershell
   cargo run --quiet --manifest-path <idle-theme>/Cargo.toml --package idle-theme-check -- check --root <repo-root> --fix
   ```
4. **Preview gated unsafe repairs (`IT002`, `IT021` — manual visual review required before removing `--dry-run`):**
   ```powershell
   cargo run --quiet --manifest-path <idle-theme>/Cargo.toml --package idle-theme-check -- check --root <repo-root> --fix --unsafe-fixes --dry-run --format json
   ```

### Out-of-Root & Sandbox Notes

- Under restricted/sandboxed agents, sibling repositories outside the active working directory (for example, `idle-market` under a separate workspace parent) may be unreadable (`skipped_unreadable` or `skipped_missing` in `cargo xtask audit-consumers`). `audit-consumers` continues past restricted repos and records the skip status cleanly without failing the remaining entries.
- Always run heavy workspace builds (`cargo clippy`, `package-release`, or UI asset builds in `idle-sync`) inside each owning repo during Step 4 migration, never inside `idle-theme` checks.
