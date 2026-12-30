//! # Common::Probe::Segment: the bundled build-output path-segment patterns
//!
//! ## Contract
//!
//! - `Table:&[&[&str]]`: each row is an ordered sequence of path components
//!   that must appear consecutively in a path to mark Land's bundled extension
//!   or build-output trees (`Sky/Target`, `Rest/Target`, ...).
//! - `MUST` match only as consecutive components in order, never as substrings
//!   (mechanism: `Components::windows` comparison in the consumer).
//!
//! ## Limits
//!
//! - Does not cover the executable-relative bundle roots (see
//!   `Common::Probe::Bundle`).
//!
//! Because: `PathSecurity` listed the segment patterns by hand; one shared
//! table names the decision for every Element.

/// Ordered component sequences identifying bundled build-output trees.
pub const Table:&[&[&str]] = &[
	&["Sky", "Target", "Static", "Application", "extensions"],

	&["Dependency", "Microsoft", "Dependency", "Editor", "extensions"],

	&["Sky", "Target"],

	&["Rest", "Target"],

	&["Dependency", "Microsoft", "Dependency", "Editor", "out"],

	&["Dependency", "Microsoft", "Dependency", "Editor", "product.json"],
];
