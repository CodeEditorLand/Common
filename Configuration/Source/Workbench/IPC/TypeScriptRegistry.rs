//! # IPC::TypeScriptRegistry: read the hand-maintained TS mirrors
//!
//! ## Contract
//!
//! - `Scan::Entries::Fn(Source) -> Vec<(String, String)>`: scrape the
//!   `Property: "wire"` pairs out of an `export default { ... } as const`
//!   registry object.
//! - `Scan::Wires::Fn(Source) -> Vec<String>`: return only the wire strings
//!   from the same scan.
//! - `Compare::Fn(Mirror, Expected) -> Outcome::Enum`: compare a declaration
//!   table against its TypeScript mirror by property and wire string.
//! - `Compare::Aliased::Fn(Mirror, Expected, Aliases) -> Outcome::Enum`: the
//!   same comparison with declared consumer-local property spellings.
//! - `Compare::Source::Fn(Source, Expected) -> Outcome::Enum`: compare against
//!   TypeScript source already in hand.
//! - `Compare::AliasedSource::Fn(Source, Expected, Aliases) -> Outcome::Enum`:
//!   compare against source already in hand, honouring declared aliases.
//! - `MUST NOT` report a read failure as agreement: an unreadable mirror is
//!   `Compare::Outcome::Enum::NotEvaluated`, never
//!   `Compare::Outcome::Enum::Agree`.
//! - Refuses a comment as a table entry: comments are stripped before the
//!   scan, so quoted wire strings in prose are not counted (mechanism:
//!   `Scan::StripComments::Fn`).
//! - Refuses a phantom entry from the type tail: the `as const` suffix is cut
//!   before the body is read (mechanism: `Scan::Body::Fn`).
//! - Refuses a set-only comparison: `Compare::Fn` checks the property pairing,
//!   not membership alone (mechanism: `BBTreeMap` lookup by property).
//! - Refuses a duplicate property on either side: it is reported in
//!   `Compare::Drift::Struct::Mismatched` rather than collapsed (mechanism:
//!   `BBTreeMap::insert` result).
//! - The flat names `Compare`, `CompareAliased`, `CompareSource`,
//!   `CompareAliasedSource`, `Outcome`, `Drift`, `ScrapeTypeScriptEntries` and
//!   `ScrapeTypeScriptWires` remain as `pub(crate)` aliases for direct
//!   `IPC::TypeScriptRegistry::*` callers (for example the `SkyEvent` parity
//!   tests).
//!
//! ## Limits
//!
//! - The scanner only reads an unquoted ASCII identifier key followed by a
//!   double-quoted wire string; a spread or computed key is skipped.
//! - Only the first `export default` object is read; nothing beyond `as const`
//!   is examined.
//! - Test-only: `IPC` declares this module behind `#[cfg(test)]`.
//!
//! Because: `Channel.ts` and `SkyEvent.ts` both mirror a Rust enum one wire
//! string at a time, so one reader keeps the two parity guards from drifting
//! apart.
//!
//! Implementation detail: `Scan::StripComments::Fn` is read only by
//! `Scan::Body::Fn`, which is read only by `Scan::Entries::Fn`, so both live
//! under `Scan` rather than at their own addresses.

/// Comment-aware scraping of the TS registry mirrors.
#[path = "TypeScriptRegistry/Scan.rs"]
pub mod Scan;

/// Comparison of a declaration table against its TS mirror.
#[path = "TypeScriptRegistry/Compare.rs"]
pub mod Compare;

pub(crate) use Compare::Aliased::Fn as CompareAliased;
pub(crate) use Compare::AliasedSource::Fn as CompareAliasedSource;
pub(crate) use Compare::Drift::Struct as Drift;
pub(crate) use Compare::Fn as Compare;
pub(crate) use Compare::Outcome::Enum as Outcome;
pub(crate) use Compare::Source::Fn as CompareSource;
pub(crate) use Scan::Entries::Fn as ScrapeTypeScriptEntries;
pub(crate) use Scan::Wires::Fn as ScrapeTypeScriptWires;
