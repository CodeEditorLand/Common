//! # Common::Boundary::Rule::TokenExceptions: product-owned sites that legitimately name one forbidden artifact

/// Product-owned sites that legitimately name one forbidden artifact.
///
/// `Rest`'s schema writer
/// (`Configuration/Source/Schema/Operation/Fn_With_Model.rs`) writes
/// `Schema.json`. `Mountain`'s `Configuration/Source/Library.rs` includes the
/// Maintain FactKeys generated `Configuration/Generated/Fact/Keys.rs` table,
/// and that generated file is itself a product-owned `Keys.rs`. Only those
/// `(file, token)` pairs are exempt; every other reference stays forbidden.
pub const Const:[(&str, &str); 3] = [
	(
		"Configuration/Source/Schema/Operation/Fn_With_Model.rs",
		"Schema.json",
	),
	("Configuration/Source/Library.rs", "Keys.rs"),
	("Configuration/Generated/Fact/Keys.rs", "Keys.rs"),
];
