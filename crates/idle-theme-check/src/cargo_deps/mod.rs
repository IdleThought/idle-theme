//! Shared Cargo manifest/lockfile inspection, `IT022` policy linting, and fleet drift analysis.

pub mod config;
pub mod fleet;
mod fleet_collect;
mod fleet_format;
pub mod inspect;
mod inspect_lock;
pub mod policy;
mod policy_checks;
pub mod semver;

pub use config::{CargoDepsConfig, CargoLockCheckMode};
pub use fleet::{
    FleetCrossLockSkew, FleetDepDrift, FleetDepsAuditReport, FleetDriftKind, FleetLockFinding,
    FleetLockKind, FleetRepoAnalysis, FleetRepoSummary, FleetTagDrift, FleetToolchainDrift,
    analyze_fleet,
};
pub use inspect::{
    CargoWorkspaceSnapshot, DeclaredDep, DepSource, LockfileDuplicate, LockfileSnapshot,
    MemberManifest, inspect_workspace, inspect_workspace_with_options,
};
pub(crate) use policy::check_repo_cargo_deps;
pub use policy::evaluate_cargo_deps_policy;
