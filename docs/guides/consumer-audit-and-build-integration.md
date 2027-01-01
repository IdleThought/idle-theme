# Consumer Audit & Build Integration Guide

Decoupled CLI, thin wrapper scripts, optional `build.rs` enforcement, and per-repo audit/fix commands for `idle-theme` consumers (`IT001`-`IT021`). Zero dependency on `.run/*.xml` IDE configurations.

## 1. Standalone CLI & Thin Wrapper Scripts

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

Runs in-process across multiple repos without invoking sibling `cargo build` jobs (alias: `consumer-check`). Never prints local absolute filesystem paths in JSON output:

```powershell
cargo xtask audit-consumers --consumers-file .idle-theme-consumers.local.toml --format json
cargo xtask audit-consumers --repo ../idle-resource --check-ai-contract --format json
cargo xtask audit-consumers --only idle-market --fix --dry-run --format json
```

## 2. Optional `build.rs` & Cargo Feature Integration (Sibling Repos)

Consumer repos that want compile-time enforcement during normal `cargo check`/`cargo build` without depending on `.run/*.xml` can gate `idle-theme-check` behind an optional Cargo feature (recommended default off so CI/dev can opt in cleanly):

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

Note: keep `cargo xtask check-theme` as the primary CI/local gate so regular incremental builds stay fast; use `--features theme-guardrails` when strict build-cycle enforcement is desired.

## 3. Consumer Audit & Fix Plan (No Heavy Builds)

Replace `<idle-theme>` with the path to your `idle-theme` checkout and `../<repo>` with each sibling repo root. All commands execute `idle-theme-check` directly without triggering full release builds on consumer workspaces.

| Repository | `.idle-theme-check.toml` Scan Targets | Notes / Sandbox Constraints |
| :--- | :--- | :--- |
| `idle-market` | `assets/styles`, `crates/idle-market-app/src`, `crates/idle-market-core/src`, `.cargo/config.toml` | May reside under a separate workspace parent outside the `idle-theme` directory; pass explicit `--root <path-to-idle-market>` or configure `.idle-theme-consumers.local.toml`. |
| `idle-orchestration` | `crates/idle-orch-app/src`, `crates/idle-orch-core/src`, `.cargo/config.toml` | Uses `crates/xtask` workspace member; run `idle-theme-check` directly for zero-build audits. |
| `idle-resource` | `assets/styles`, `crates/idle-resource-app/src`, `.cargo/config.toml` | Has `xtask/src/check_theme.rs` enforcing `legacy_stage = "strict"` + `ai/` parity. |
| `idle-sim-craft` | `assets/styles`, `crates/idle-sim-craft-app/src`, `.cargo/config.toml` | Contains `allow_domain_files` (`domain_nikke.css`) and `allow_vars`; safe `--fix` respects those allowlists automatically. |
| `idle-sync` | `apps/idle-sync-desktop/ui/src`, HTML entrypoints, `apps/idle-sync-desktop/src`, platform scripts, `.cargo/config.toml` | Keep `apps/idle-sync-desktop/ui/src/theme/*` managed via `sync-theme` (`IT013`-`IT017` exempt generated bridge files). |

### Per-Repo Command Sequence (Repeat for Each Sibling)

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

- Under restricted/sandboxed agents, sibling repositories outside the active working directory may be unreadable (`skipped_unreadable` or `skipped_missing` in `cargo xtask audit-consumers`). `audit-consumers` continues past restricted repos and records the skip status cleanly without failing the remaining entries.
- Always run heavy workspace builds (`cargo clippy`, `package-release`, `npm run build` in `idle-sync`) inside each owning repo during Step 4 migration, never inside `idle-theme` checks.
