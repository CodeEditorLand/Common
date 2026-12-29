//! # Common::Test::Boundary::Token_Exceptions_Allow_Only_The_Product_Owned_Writer

#[test]
fn Fn() {
	assert!(Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema.rs",
		"Schema.json"
	));

	assert!(Common::Boundary::Token_Allowed(
		"Configuration/Source/Library.rs",
		"Keys.rs"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Other.rs",
		"Keys.rs"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Fact/VSCodeSchema.rs",
		"Schema.json"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema.rs",
		"Dictionary.json"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema.rs",
		"Keys.json"
	));
}
