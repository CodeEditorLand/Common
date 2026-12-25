//! # Build::Dev: the single Rust provider for the dev-only defines
//!
//! ## Contract
//!
//! - `Provider::Resolve::Fn(Env) -> bool`: returns a non-empty `Env["__DEV__"]`
//!   parsed as `"true"`/`"false"` verbatim; otherwise `true` unless
//!   `NODE_ENV=production` and `TAURI_ENV_DEBUG` is not `"true"`.
//! - `Tracking::Track::Fn(Env) -> bool`: the same with
//!   `Env["__TRACK_DISPOSABLES__"]` first, falling back to
//!   `Provider::Resolve::Fn(Env)`.
//! - `Provider::Value::Fn()` / `Tracking::Track_Value::Fn()`: resolve over the
//!   current process environment. Rest Compile folds `__DEV__` and
//!   `__TRACK_DISPOSABLES__` as boolean literals; the Rust orchestrators pass
//!   the same `"true"`/`"false"` strings to Sky/Cocoon.
//! - `MUST` be the only place that decides the development derivation.
//!
//! ## Limits
//!
//! - A non-boolean `__DEV__`/`__TRACK_DISPOSABLES__` env value is ignored and
//!   recomputed from `NODE_ENV`/`TAURI_ENV_DEBUG`.

/// development-flag parsing, resolution and value
pub mod Provider;

/// disposable-tracking resolution and value
pub mod Tracking;

#[cfg(test)]
mod tests;
