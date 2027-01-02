//! # Build::Define: the build-time define vocabulary
//!
//! ## Contract
//!
//! - `Table::Const: &[(&str, &str, &str, &str)]`: the `(Define, Env, Default,
//!   Kind)` rows the JavaScript bundlers share; `Define` is the identifier the
//!   bundler substitutes (`__DEV__`, `import.meta.env.Beam`), `Env` the
//!   variable that supplies the value, `Default` the fallback (a string literal
//!   or a named string constant resolved by `Derive::Define::Extract`), `Kind`
//!   the derivation.
//! - `Kind` is one of `Dev` (`true` unless `NODE_ENV=production` and not
//!   `TAURI_ENV_DEBUG=true`), `Build` (`DEVELOPMENT-`/`PRODUCTION-` plus
//!   `Increment`) or `Env` (the JSON string of `Env[Env] ?? Default`); the the
//!   `Dev` derivation is owned by `Common::Build::Dev` and the `Build`
//!   derivation by `Common::Build::Increment` (Rest Compile folds their values
//!   into every compiled module; the Rust orchestrators pass the same values to
//!   Sky as `__DEV__`, `__TRACK_DISPOSABLES__` and `__INCREMENT__`). The
//!   `ResolveDefines` function in the TypeScript mirror passes those provided
//!   values through and derives only the `Env` kind.
//! - Refuses a fourth `Kind`: `DefineKind` in the mirror is the closed union
//!   `Dev | Build | Env` (mechanism: TypeScript type).
//! - `MUST` mirror this table into
//!   `Element/Wind/Source/Configuration/Defines.ts`; the mirror is generated
//!   from this table by Maintain Codegen Sync and freshness-checked by the
//!   build (no source-text drift test).
//! - `Resolve::Fn(Env) -> Vec<(String, String)>`: returns `(Define, Literal)`
//!   for every row, where `Literal` is the JavaScript literal the bundlers
//!   substitute; `JSON::Fn(Env)` serializes that map for the TypeScript
//!   mirror's `__LAND_DEFINES__` pass-through.
//!
//! ## Limits
//!
//! - Does not derive a value: `ResolveDefines` in Wind's `Defines.ts` does, and
//!   a new kind is a change there first.
//! - Does not write the mirror: Maintain Codegen Sync owns the generated
//!   `Defines.ts` and the generated-output freshness gate enforces it.
//!
//! Because: `Maintain Codegen Sync` mirrors this table into the TypeScript
//! file the bundlers call, so a bundler never hand-lists a define again.

/// The build-time defines every bundler substitutes, in one table.
pub mod Table;

/// Resolve every row of `Table::Const` for one environment.
///
/// Each returned literal is the JavaScript source the bundler substitutes:
/// `true`/`false` for `Dev`, a quoted string for `Build` and `Env`.
pub mod Resolve;

/// Serialize `Resolve::Fn(Env)` as a JSON object for the TypeScript mirror.
pub mod JSON;

/// Snapshot only the process variables the define resolvers inspect.
pub mod Environment;

#[cfg(test)]
mod tests;
