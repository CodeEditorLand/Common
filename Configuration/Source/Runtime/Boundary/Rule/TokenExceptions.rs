//! # Common::Boundary::Rule::TokenExceptions: product-owned writers that legitimately name one forbidden artifact

/// Product-owned writers that legitimately name one forbidden artifact.
///
/// `Rest`'s schema parser (`Configuration/Source/Schema.rs`) owns the VS Code
/// schema model and writes `Schema.json` when Water calls it. Only that
/// `(file, token)` pair is exempt; every other reference stays forbidden.
pub const Const:[(&str, &str); 1] =
	[("Configuration/Source/Schema.rs", "Schema.json")];
