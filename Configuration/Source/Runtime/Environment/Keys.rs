//! # Environment::Keys: the shared environment-key vocabulary
//!
//! ## Contract
//!
//! - `Caller::Const:&[&str]`: the caller variables the shell re-applies after
//!   every `.env.Land*` file, in `CodegenProduct::Product::Environment` order.
//! - `Shell::Const:&[&str]`: the shell variables the build system owns and
//!   merges into the run environment, in `Run::Environment::Resolve` order.
//! - `Build::Const:&[&str]`: the variables that belong to the build system, in
//!   `Build::Const::CLI` order.
//! - `PlistSkip::Const:&[&str]`: the build-time keys that must not leak into
//!   the bundle's `LSEnvironment`, in `Build::Const::Environment::Plist` order.
//! - `MUST` keep every environment-key vocabulary in this one table: consumers
//!   reference these consts and never re-list the names (mechanism: shared
//!   `const` slices).
//!
//! ## Limits
//!
//! - Does not parse or validate an environment; `Compositional::Environment`
//!   owns the parser and the merge.
//! - Does not decide which values are valid; each consumer owns its policy.
//!
//! Because: four Maintain modules read the same key vocabulary; one owner keeps
//! the membership and order from drifting.

/// The caller variables the shell re-applied after every file.
pub mod Caller;

/// The shell variables the build system owns, in run-merge order.
pub mod Shell;

/// The variables that belong to the build system, in build-filter order.
pub mod Build;

/// The build-time keys that must not leak into the bundle's `LSEnvironment`.
pub mod PlistSkip;
