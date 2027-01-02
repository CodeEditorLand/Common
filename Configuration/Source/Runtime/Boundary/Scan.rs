//! # Common::Boundary::Scan: boundary text and manifest scanners
//!
//! ## Contract
//!
//! - `Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered
//!   forbidden token hits in code lines; `//` comments are not facts.
//! - `Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency names
//!   declared under `[dependencies]`, `[build-dependencies]` or
//!   `[dev-dependencies]`, including target-specific tables, subtables and
//!   dotted keys.
//! - `Facades_Of::Fn(Text) -> Vec<(usize, String)>`: cross-plane `pub use`
//!   facade lines parsed from product source with `syn`.

/// Line-numbered hits of a forbidden token in code lines.
pub mod Scan_Text;

/// Forbidden dependency names declared in a Cargo manifest.
pub mod Deps_Of;

/// Cross-plane `pub use` facade lines parsed from product source.
pub mod Facades_Of;

/// Returns the code part of `Line`: everything before the first `//` that is
/// outside a string or char literal.
mod Code_Of;

/// Whether `Section` is one of Cargo's dependency table headers.
mod Dependency_Section;

/// Whether `Parent` is a dependency table header without brackets.
mod Dependency_Parent;
