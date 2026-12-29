//! # Common::Boundary::Rule::TokenExceptions: product-owned writers that legitimately name one forbidden artifact

/// Product-owned writers that legitimately name one forbidden artifact.
///
/// `Rest`'s schema parser (`Configuration/Source/Schema.rs`) owns the VS Code
/// schema model. `Mountain`'s `Configuration/Source/Library.rs` includes the
/// Maintain FactKeys generated `Configuration/Generated/Fact/Keys.rs` table.
/// Only those `(file, token)` pairs are exempt; every other reference stays
/// forbidden.
pub const Const:[(&str, &str); 2] = [
	("Configuration/Source/Schema.rs", "Schema.json"),
	("Configuration/Source/Library.rs", "Keys.rs"),
];
