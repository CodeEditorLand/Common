//! # IPC::TypeScriptRegistry::Scan: comment-aware TypeScript registry scraping
//!
//! ## Contract
//!
//! - `StripComments::Fn(Source) -> String`: removes `//` line comments and
//!   `/* ... */` block comments while leaving quoted, single-quoted and
//!   template literals untouched.
//! - `Body::Fn(Source) -> Option<String>`: the `export default { ... }` body,
//!   with the `as const` type tail cut.
//! - `Entries::Fn(Source) -> Vec<(String, String)>`: scrape the
//!   `Property: "wire"` pairs out of an `export default { ... } as const`
//!   registry object.
//! - `Wires::Fn(Source) -> Vec<String>`: return only the wire strings from the
//!   same scan.

/// Remove TypeScript comments while leaving literals untouched.
#[path = "Scan/StripComments.rs"]
pub mod StripComments;

/// The `export default { ... }` body with the `as const` tail cut.
#[path = "Scan/Body.rs"]
pub mod Body;

/// Scrape the `Property: "wire"` pairs out of a TS registry object.
#[path = "Scan/Entries.rs"]
pub mod Entries;

/// Scrape the wire strings out of a TS registry object.
#[path = "Scan/Wires.rs"]
pub mod Wires;
