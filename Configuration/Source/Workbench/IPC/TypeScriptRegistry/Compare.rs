//! # IPC::TypeScriptRegistry::Compare: compare a declaration table against its TypeScript mirror
//!
//! ## Contract
//!
//! - `Fn(Mirror, Expected) -> Outcome::Enum`: compare a declaration table
//!   against its TypeScript mirror by property and wire string.
//! - `Aliased::Fn(Mirror, Expected, Aliases) -> Outcome::Enum`: the same
//!   comparison with declared consumer-local property spellings.
//! - `Source::Fn(Source, Expected) -> Outcome::Enum`: compare against
//!   TypeScript source already in hand.
//! - `AliasedSource::Fn(Source, Expected, Aliases) -> Outcome::Enum`: compare
//!   against source already in hand, honouring declared aliases.
//! - `MUST NOT` report a read failure as agreement: an unreadable mirror is
//!   `Outcome::Enum::NotEvaluated`, never `Outcome::Enum::Agree`.
//! - Refuses a set-only comparison: `Fn` checks the property pairing, not
//!   membership alone (mechanism: `BBTreeMap` lookup by property).
//! - Refuses a duplicate property on either side: it is reported in
//!   `Drift::Struct::Mismatched` rather than collapsed (mechanism:
//!   `BBTreeMap::insert` result).

/// Why a mirror and its declaration disagree.
#[path = "Compare/Drift.rs"]
pub mod Drift;

/// The result of comparing a declaration against a mirror.
#[path = "Compare/Outcome.rs"]
pub mod Outcome;

/// Compare one declaration table against its TypeScript mirror.
#[path = "Compare/Aliased.rs"]
pub mod Aliased;

/// Compare one declaration table against TypeScript source already in hand.
#[path = "Compare/Source.rs"]
pub mod Source;

/// Compare against TypeScript source, honouring declared spelling aliases.
#[path = "Compare/AliasedSource.rs"]
pub mod AliasedSource;

/// Compare one declaration table against its TypeScript mirror.
///
/// `Expected` is the declaration's `(Variant, Wire)` pairs in source order. A
/// duplicate property on either side is reported as a mismatch rather than
/// silently collapsed.
pub(crate) fn Fn(Mirror:&Path, Expected:&[(String, String)]) -> Outcome::Enum {

	Aliased::Fn(Mirror, Expected, &[])
}

use std::path::Path;
