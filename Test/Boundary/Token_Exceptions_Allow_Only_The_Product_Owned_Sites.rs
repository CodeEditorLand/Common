//! # Common::Test::Boundary::Token_Exceptions_Allow_Only_The_Product_Owned_Sites: token exceptions allow only the product-owned sites

#[test]
fn Fn() {
	assert!(Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema/Operation/Fn_With_Model.rs",
		"Schema.json"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema.rs",
		"Schema.json"
	));

	assert!(Common::Boundary::Token_Allowed(
		"Configuration/Source/Library.rs",
		"Keys.rs"
	));

	assert!(Common::Boundary::Token_Allowed(
		"Configuration/Generated/Fact/Keys.rs",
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
		"Configuration/Source/Schema/Operation/Fn_With_Model.rs",
		"Dictionary.json"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema/Operation/Fn_With_Model.rs",
		"Keys.json"
	));
}
