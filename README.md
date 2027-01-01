# idle-theme

Unified design system, pure-Rust token engine, monochrome SVG icon registry, headless Dioxus `0.7.10` UI primitives, zero-Node Tauri/TypeScript bridge, and mechanical AI guardrails shared across `idle-market`, `idle-resource`, `idle-sync`, `idle-sim-craft`, and `idle-orchestration`.

- **Toolchain:** Rust Edition `2024` | Cargo Resolver `3` | MSRV `1.95` | `#![forbid(unsafe_code)]`
- **Status:** Active (`7` workspace crates including `idle-theme-studio`, `ai/` contract, `ts/` bridge, `xtask`, `.run/` configs, orchestration & conversation primitives).
- **Design Guarantees:** Zero Node.js/npm inside this repo, zero external font/CSS CDNs (`COEP: require-corp` safe), UTF-8 (no BOM), LF-only line endings, and strict per-file line-count caps.

## Key Capabilities

- **16 Canonical Themes (10 Dark / 6 Light)** with 20 semantic palette slots, cross-app `series_1`..`series_8` serde aliases, and legacy `"dark"`/`"light"` alias resolution.
- **11 Polarity-Aware Accent Swatches** (including `mint-frost` and `lime-spark`), automatic WCAG 2.1 ink selection, and programmatic AA/AAA matrix verification across all 16 x 11 combinations.
- **37-Group / 93-Icon Monochrome SVG Registry** (`24x24` `viewBox`, `[2, 22]` safe grid, `stroke-width="1.75"`, round cap/join) with typed Rust primitives (`SvgPrimitive`) and Trusted-Types-safe `createElementNS` TS output.
- **Zero-Bundler Modular CSS (`--it-*` / `.it-*`)** compiled with `include_str!` + `concat!`, `color-mix(in oklch, ...)` derived tints, strict 3-plane blur budget, `comfortable`/`compact` density modifiers, and `prefers-reduced-motion` / `prefers-reduced-transparency` support.
- **100% Headless Dioxus `0.7.10` Primitives** across shell, container, control, data, feedback, and agent & workflows categories plus the 9-section `ItAppearanceSettingsPanel` with zero desktop/WebView/GTK/Tokio dependencies.
- **Deterministic Exports & AI Guardrails** (`IT001`-`IT021`) enforced by `idle-theme-check` and `cargo xtask check`.

## Workspace Crate Map

| Path | Role | Phase |
| :--- | :--- | :---: |
| `crates/idle-theme-core` | Pure-Rust color math, 16 themes, 11 swatches, config, resolution, WCAG 2.1 (`serde` + `thiserror`; optional `json`) | Phase 2 |
| `crates/idle-theme-css` | Zero-bundler static CSS modules (`<= 350` lines each), dynamic `:root`/scoped emitter, token catalog | Phase 2 |
| `crates/idle-theme-icons` | Zero-dep monochrome SVG icon registry (`93` `IconId` variants across `37` semantic groups) | Phase 2 |
| `crates/idle-theme-dioxus` | Headless Dioxus `0.7.10` UI primitives, orchestration components, and 9-section `ItAppearanceSettingsPanel` | Phase 2 |
| `crates/idle-theme-check` | Library + CLI linter (`IT001`-`IT021`), WCAG matrix checker, AI contract & TS bridge exporter | Phase 2 |
| `xtask` | Workspace automation CLI (`check`, `lint`, `export-contract`, `export-ts`, `verify-determinism`, `verify-wcag`, `release-prep`, `bump`, `publish`, `package-release`, `run-release`, `sweep-target`) | Phase 2 |
| `crates/idle-theme-studio` | Native desktop workbench UI (active workspace crate) | Phase 3 |
| `ai/` | Deterministically generated `AI_UI_CONTRACT.md` and `manifest.json` | Phase 2 |
| `ts/` | Deterministically generated zero-Node CSS/TS bridge (`idle-sync`) | Phase 2 |

## Consuming `idle-theme`

### Tagged HTTPS Git Dependency (Default / CI / Docker)

```toml
[workspace.dependencies]
idle-theme-core   = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.0" }
idle-theme-css    = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.0" }
idle-theme-icons  = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.0" }
idle-theme-dioxus = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.0" } # omit in idle-sync
idle-theme-check  = { git = "https://github.com/IdleThought/idle-theme.git", tag = "v0.1.0", default-features = false }
```

### Local Pre-Release Iteration (Uncommitted `[patch]`)

Place temporary local overrides in a gitignored `.cargo/config.local.toml` (never in committed `.cargo/config.toml`; rule `IT011` rejects committed local `[patch]` paths pointing at `idle-theme.git`):

```toml
[patch."https://github.com/IdleThought/idle-theme.git"]
idle-theme-core   = { path = "../idle-theme/crates/idle-theme-core" }
idle-theme-css    = { path = "../idle-theme/crates/idle-theme-css" }
idle-theme-icons  = { path = "../idle-theme/crates/idle-theme-icons" }
idle-theme-dioxus = { path = "../idle-theme/crates/idle-theme-dioxus" }
idle-theme-check  = { path = "../idle-theme/crates/idle-theme-check" }
```

Run Cargo with `--config .cargo/config.local.toml` while iterating locally.

## Workspace Commands (`cargo xtask`)

`.cargo/config.toml` defines `xtask = "run --package xtask --"`.

| Command | Description |
| :--- | :--- |
| `cargo xtask check [--offline]` | Runs all 10 gates: `fmt --check`, `clippy` (default & `--all-features`), `test` (default & `--all-features`), `idle-theme-check` lint, `verify-determinism`, `verify-wcag`, dependency purity, and repo hygiene. |
| `cargo xtask lint [--path <dir>] [--config <file>] [--format text\|json] [--json] [--fix] [--dry-run] [--unsafe-fixes]` | Runs `idle-theme-check` rules `IT001`-`IT021` with schema v2 AI JSON reporting, safe `--fix` (`IT009`/`IT011`/`IT016`/`IT018`/`IT019`), and gated `--unsafe-fixes` (`IT002`/`IT021`). |
| `cargo xtask audit-consumers [--repo <dir>] [--consumers-file <file>] [--only <name>] [--format text\|json] [--fix] [--dry-run] [--unsafe-fixes] [--check-ai-contract]` | Audits one or more consumer repos in-process without running sibling Cargo builds (alias: `consumer-check`). |
| `cargo xtask export-contract [--out <dir>] [--check]` | Regenerates (or verifies) `ai/AI_UI_CONTRACT.md` and `ai/manifest.json`. |
| `cargo xtask export-ts [--out <dir>] [--check] [--legacy-aliases]` | Regenerates (or verifies) the 9-file zero-Node TS/CSS bridge under `ts/`. |
| `cargo xtask verify-determinism` | Regenerates `ai/` and `ts/` twice in memory and asserts SHA-256 byte-for-byte parity with disk (`11/11`). |
| `cargo xtask verify-wcag` | Verifies WCAG 2.1 AA/AAA contrast across all 16 built-in themes x 11 swatches. |
| `cargo xtask release-prep [--version <X.Y.Z>] [--dry-run]` | Read-only release readiness check (SemVer validation, prerequisite checks, manual tag checklist, consumer snippet). Never modifies files or runs mutating git commands. |
| `cargo xtask bump <X.Y.Z> [--dry-run]` | Validates SemVer and updates `workspace.package.version` in root `Cargo.toml`. |
| `cargo xtask publish [--bump patch\|minor\|major \| --version <X.Y.Z>] [--message <msg>] [--upgrade-consumers] [--consumers-file <path>] [--dry-run] [--no-push]` | Bumps version, refreshes `Cargo.lock`, regenerates `ai/` + `ts/`, runs the 10/10 `check` gate first (aborting before any git mutation on failure), commits releasable paths, tags `v<target>`, pushes `origin main --tags`, and optionally upgrades clean migrated consumers. |
| `cargo xtask package-release [--keep-debug \| --clean-all]` | Builds `idle-theme-studio` (`--release`), verifies `0` loose `.dll` files, atomically stages `runnable-executable/idle-theme-studio.exe`, and wipes `target/` to ~0 GB by default (`--clean-all` alias). Pass `--keep-debug` to clean only `target/release/` and keep `<= 3 GiB / 2d` warm `target/debug/`. |
| `cargo xtask run-release` | Launches `runnable-executable/idle-theme-studio.exe` directly without invoking Cargo. |
| `cargo xtask sweep-target [--dry-run] [--max-age-days <N>] [--max-gb <N>] [--all]` | Prunes `target/` build/incremental caches strictly under `<repo_root>/target` (default `<= 3 GiB / 2d`, always preserving the single newest `build/<crate>/<hash>` per crate). `--all` wipes `target/` to ~0 GB while preserving the running `xtask` executable. |

### Automated Publish & Consumer Upgrades

Running `cargo xtask publish --bump patch --upgrade-consumers` (or clicking `.run/9_Publish_Patch_And_Upgrade_Apps.run.xml`) performs preflight checks on `main`, runs the full 10/10 gate before touching git, publishes the annotated tag, and reads the optional gitignored `.idle-theme-consumers.local.toml` manifest to upgrade every clean `main` consumer repository that references `idle-theme.git`. Omitting `--upgrade-consumers` (`cargo xtask publish --bump patch` or `.run/11_Publish_Patch_Only.run.xml`) bumps, commits, creates the annotated `v<target>` git tag, and pushes `origin main --tags` without upgrading consumer repositories:

```toml
[[consumer]]
name = "my-app"
path = "../my-app"
copy_ai = true
sync_cmds = []
verify_cmds = [["cargo", "xtask", "check-theme"]]
stage_paths = ["Cargo.toml", "Cargo.lock", "ai"]
auto_commit = true
auto_push = true
```

Consumers whose path is missing, whose `Cargo.toml` does not yet reference `idle-theme.git`, or whose working tree is dirty / not on `main` are skipped cleanly without edits. Always pass `--dry-run` first to preview the version bump, staged paths, and consumer statuses with zero mutations.

## IntelliJ / RustRover Run Configurations (`.run/`)

All `xtask`-backed configs use `buildProfileId="dev"`, the built-in `run --package xtask -- <subcommand>` command (never the terminal alias `xtask ...`), and `<method v="2" />` for IntelliJ IDEA 2026.3 compatibility. `1. Run Studio (Desktop - Release)` uses `ShConfigurationType` to launch `.\runnable-executable\idle-theme-studio.exe` directly without invoking Cargo or recreating `target/`.

| File | Name | Type / Command | Status |
| :--- | :--- | :--- | :---: |
| `.run/0_Build_Studio_Release.run.xml` | `0. Build Studio (Desktop - Release)` | `run --package xtask -- package-release` | Active |
| `.run/1_Run_Studio_Release.run.xml` | `1. Run Studio (Desktop - Release)` | `ShConfigurationType`: `.\runnable-executable\idle-theme-studio.exe` | Active |
| `.run/2_Run_Studio_Debug.run.xml` | `2. Run Studio (Desktop - Debug + Logs)` | `run -p idle-theme-studio` | Active |
| `.run/3_Check_Workspace_All.run.xml` | `3. Check: Workspace All (xtask check)` | `run --package xtask -- check` | Active |
| `.run/4_Test_Workspace_All.run.xml` | `4. Test: Workspace All` | `test --workspace` | Active |
| `.run/5_Check_Clippy_Workspace.run.xml` | `5. Check: Clippy (Workspace -D warnings)` | `clippy --workspace --all-targets -- -D warnings` | Active |
| `.run/6_Export_AI_Contract.run.xml` | `6. Export: AI Contract & Manifest` | `run --package xtask -- export-contract` | Active |
| `.run/7_Export_TS_Bridge.run.xml` | `7. Export: TS Bridge (idle-sync ts/)` | `run --package xtask -- export-ts` | Active |
| `.run/8_Release_Prep_DryRun.run.xml` | `8. Release: Prep Dry-Run` | `run --package xtask -- release-prep --dry-run` | Active |
| `.run/9_Publish_Patch_And_Upgrade_Apps.run.xml` | `9. Release: Publish Patch & Upgrade Apps` | `run --package xtask -- publish --bump patch --upgrade-consumers` | Active |
| `.run/10_Sweep_Target_Cache.run.xml` | `10. Maintenance: Sweep Target Cache (<= 3 GB / 2d)` | `run --package xtask -- sweep-target` | Active |
| `.run/11_Publish_Patch_Only.run.xml` | `11. Release: Publish & Tag Patch Only` | `run --package xtask -- publish --bump patch` | Active |

## AI Guardrails & Stop-and-Propose Protocol

Generated artifacts [`ai/AI_UI_CONTRACT.md`](ai/AI_UI_CONTRACT.md) and [`ai/manifest.json`](ai/manifest.json) are the single source of truth for automated UI enforcement across `IT001`-`IT021` (raw colors, raw dimensions, inline SVGs, banned Unicode icons, Single-Tooltip, button parity, approved `--it-*`/`.it-*` symbols, 3-plane blur budget, legacy unprefixed vars, COEP external URLs & local path leaks, safety/UTF-8/LF hygiene, line caps, Tier 3 advisory checks, and M3/WCAG/APG/HIG standards).

If a required component, variant, token, or icon does not exist in `ai/manifest.json`, stop before inventing bespoke CSS, raw colors, raw dimensions, inline SVGs, or emoji icons, and emit:

```markdown
[IDLE-THEME PROPOSAL]
- Consuming App & Screen: <app-id> — <repo-relative file path / route>
- Gap Type: <Component | Variant | Token | Icon | Domain Namespace Extension>
- Requested Name: <e.g., IconId::Filter / .it-stepper / --it-z-banner>
- Closest Existing Primitive: <existing It* / IconId / --it-* token and why it falls short>
- Scope Assessment: <Reusable across 2+ apps (add to idle-theme) | App-domain only (allowlist in idle-theme-check.toml)>
- Proposed Spec: <API/props, states, Comfortable vs Compact sizing, ARIA/keyboard, WCAG notes>
- Workaround Blocked: Confirm whether I should (A) add this to idle-theme & tag a release, (B) allowlist as app-domain in idle-theme-check.toml, or (C) reuse the closest existing primitive.
```

## Documentation Index

- [`docs/spec/001-architecture.md`](docs/spec/001-architecture.md) — Workspace architecture, crate DAG, and app consumption model
- [`docs/spec/002-tokens-density-guidelines.md`](docs/spec/002-tokens-density-guidelines.md) — Tokens, palettes, swatches, density, and WCAG specifications
- [`docs/spec/003-component-icon-catalog.md`](docs/spec/003-component-icon-catalog.md) — Canonical 36-group icon and 35-type component catalog
- [`docs/plans/001-core-and-guardrails-plan.md`](docs/plans/001-core-and-guardrails-plan.md) — Phase 2 implementation plan (Waves 1-6)
- [`docs/guides/consumer-audit-and-build-integration.md`](docs/guides/consumer-audit-and-build-integration.md) — Thin wrapper scripts (`scripts/check-theme.{ps1,sh}`), optional `build.rs` integration, and per-repo audit/fix commands
- [`ai/AI_UI_CONTRACT.md`](ai/AI_UI_CONTRACT.md) — Compact AI ruleset, theme WCAG ratios, and proposal protocol
- Phase 3 (`docs/plans/002-studio-ui-plan.md`, upcoming) introduces the `crates/idle-theme-studio` desktop workbench.
