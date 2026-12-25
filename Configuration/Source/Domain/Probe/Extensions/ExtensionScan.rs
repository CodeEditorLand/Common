//! # Common::Probe::ExtensionScan: extension scanner policy tables
//!
//! ## Contract
//!
//! - `Deny::DenyList::Const:&[&str]`: top-level directory names under an
//!   extensions root that are never extensions themselves (build output, shared
//!   deps, test fixtures).
//! - `Deny::TestOnlyExtensions::Const:&[&str]`: extension directory names that
//!   only serve the upstream VS Code test harness and are excluded unless the
//!   `Test` switch is enabled.
//! - `Path::BuiltinScanPaths::Const:&[&str]`: ordered executable-relative
//!   suffixes of the built-in extension scan paths; each row is also exported
//!   as its own named constant so consumers never re-type the literal.
//! - `Path::ExtensionsDirectoryName::Const`, `Path::LegacyUserRoot::Const`: the
//!   shared path segments every extension-root join uses.
//! - `Environment::TestEnvKey::Const`, `Environment::SkipEnvKey::Const`,
//!   `Environment::ShipEnvKey::Const`, `Environment::LodgeEnvKey::Const`,
//!   `Environment::ExtendEnvKey::Const`, `Environment::ProbeEnvKey::Const`: the
//!   environment keys the extension scanner and scan-path configurator read;
//!   `Environment::EnabledValues::Const` and `Policy::IsEnabled::Fn` own the
//!   truthy switch values (`1`, `true`).
//! - `MUST` match directory names by exact equality and switches by exact value
//!   equality (mechanism: slice iteration and `str` comparison).
//!
//! ## Limits
//!
//! - Static policy only: no filesystem access, normalisation or platform
//!   awareness.
//! - Does not decide which built-in paths exist; consumers keep their
//!   `exists`/`is_dir` guards.
//!
//! Because: the deny list, test-only set, built-in scan paths and env keys
//! were hand-copied in Mountain's `Scanner` and `ScanPathConfigure`; one
//! shared table keeps every Element reading the same rows.

/// extension directory deny and test-only tables
pub mod Deny;

/// extension-root path segments and built-in scan paths
pub mod Path;

/// extension-scanner environment keys and enabled values
pub mod Environment;

/// extension-scanner switch evaluation
pub mod Policy;
