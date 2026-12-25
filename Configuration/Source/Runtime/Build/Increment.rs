//! # Build::Increment: the single Rust provider for `__INCREMENT__`
//!
//! ## Contract
//!
//! - `Resolve::Fn(Env) -> String`: returns a non-empty `Env["__INCREMENT__"]`
//!   verbatim (an orchestrator already resolved the whole build); otherwise the
//!   canonical value: `PRODUCTION-` or `DEVELOPMENT-` (by `NODE_ENV`) plus the
//!   trimmed `Increment` env when non-empty, else `"Unversioned"` in production
//!   or the current unix-millisecond stamp in development.
//! - `Value::Fn() -> String`: `Resolve::Fn` over the current process
//!   environment. Rest Compile folds this into every compiled module that
//!   references `__INCREMENT__`; Maintain Pages passes it to Sky's Astro build
//!   as the `__INCREMENT__` environment variable.
//! - `MUST` be the only place that decides the increment prefix and fallback.
//!
//! ## Limits
//!
//! - Does not compute the Rest-tree digest; callers supply the raw digest in
//!   `Increment`.
//! - The development fallback is wall-clock based, so two processes without a
//!   supplied `Increment` can differ; a supplied digest equalizes the build.

/// Resolve the canonical `__INCREMENT__` value for one environment.
pub mod Resolve;

/// Resolve::Fn the canonical `__INCREMENT__` value from the process
/// environment.
pub mod Value;

#[cfg(test)]
mod tests;
