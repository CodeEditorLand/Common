//! # Common::ObjectOwnership::Test: duplicate prefixes and a missing family row are refused by the validator (L2, L5, L7)

#[test]
fn Provider_Registration_Families_Use_Ownership_Slugs() {
	for Row in crate::Provider::Registration::Rows {
		let Ownership = Find::By_Slug(Row.Name).unwrap_or_else(|| {
			panic!("provider family {} has no ownership row", Row.Name)
		});

		assert_eq!(Ownership.Family.As_Str(), Row.Name);
	}
}

#[test]
fn Authored_Table_Validates_And_Covers_Every_Family() {
	Validate::Table(Table::Rows).expect("authored table validates");

	for Family in Family::ObjectOwnershipFamilyEnumType::ALL {
		assert!(Find::Fn(*Family).is_some(), "missing row for {Family}");
	}

	assert_eq!(
		Find::By_Slug("scm-provider").map(|Row| Row.Family),
		Some(Family::ObjectOwnershipFamilyEnumType::SCMProvider)
	);

	assert!(Find::By_Slug("no-such-family").is_none());
}

#[test]
fn Dom_Handles_Round_Trip_For_Every_Row() {
	for Row in Table::Rows {
		let ID = match Row.ID_Shape {
			IDShape::ObjectOwnershipIDShapeEnum::NumericHandle => "42",

			IDShape::ObjectOwnershipIDShapeEnum::StableIdentifier
			| IDShape::ObjectOwnershipIDShapeEnum::Mixed => "object-42",
		};

		assert!(
			Dom::Validate_ID(Row, ID),
			"{} refuses {ID}",
			Row.Family.As_Str()
		);

		let Handle = Dom::Dom_ID(Row, ID);

		assert_eq!(Handle, format!("{}{}", Row.Dom_Prefix, ID));

		assert_eq!(Dom::Parse_Dom_ID(Row, &Handle).as_deref(), Some(ID));

		assert!(Dom::Validate_Dom_Handle(Row, ID, &Handle));

		assert!(!Dom::Validate_Dom_Handle(Row, ID, "unrelated-handle"));

		assert_eq!(Dom::Key(Row, ID), format!("{}:{ID}", Row.Family.As_Str()));
	}

	let Numeric = Find::By_Slug("scm-provider").expect("scm row");

	assert!(Dom::Validate_ID(Numeric, "0"));

	assert!(!Dom::Validate_ID(Numeric, "scm0"));

	assert!(!Dom::Validate_ID(Numeric, "1a"));

	assert_eq!(Dom::Dom_ID(Numeric, "0"), "scm0");

	assert_eq!(Dom::Parse_Dom_ID(Numeric, "scm0").as_deref(), Some("0"));

	assert_eq!(Dom::Parse_Dom_ID(Numeric, "status.foo"), None);
}

/// Duplicate prefixes and a missing family row are refused by the validator
/// (L2, L5, L7).
#[test]
fn Duplicate_Prefix_And_Missing_Family_Are_Refused() {
	let mut Duplicated = Table::Rows.to_vec();

	Duplicated[1].Dom_Prefix = Duplicated[0].Dom_Prefix;

	assert!(Validate::Table(&Duplicated).is_err());

	let Truncated = &Table::Rows[..Table::Rows.len() - 1];

	assert!(
		Validate::Table(Truncated).is_err(),
		"a missing family row must be refused"
	);

	let mut Duplicated_Family = Table::Rows.to_vec();

	Duplicated_Family[1].Family = Duplicated_Family[0].Family;

	assert!(
		Validate::Table(&Duplicated_Family).is_err(),
		"a duplicate family row must be refused"
	);
}

#[test]
fn Rendered_Projections_Derive_From_The_Table_And_Vocabularies() {
	let TypeScript = Render::TypeScript();

	for Family_Value in Family::ObjectOwnershipFamilyEnumType::ALL {
		assert!(
			TypeScript.contains(&format!("\t| \"{}\"", Family_Value.As_Str())),
			"family union lists {}",
			Family_Value.As_Str()
		);
	}

	for Shape in IDShape::ObjectOwnershipIDShapeEnum::ALL {
		assert!(
			TypeScript.contains(&format!("\t| \"{}\"", Shape.As_Str())),
			"id-shape union lists {}",
			Shape.As_Str()
		);
	}

	for Registration_Value in
		Registration::ObjectOwnershipRegistrationEnum::ALL
	{
		assert!(
			TypeScript.contains(&format!("\"{}\"", Registration_Value.As_Str())),
			"registration union lists {}",
			Registration_Value.As_Str()
		);
	}

	for Disposal_Value in Disposal::ObjectOwnershipDisposalEnum::ALL {
		assert!(
			TypeScript.contains(&format!("\t| \"{}\"", Disposal_Value.As_Str())),
			"disposal union lists {}",
			Disposal_Value.As_Str()
		);
	}

	for Owner in OwnerRole::ObjectOwnershipOwnerRoleEnum::ALL {
		assert!(
			TypeScript.contains(&format!("\t| \"{}\"", Owner.As_Str())),
			"owner-role union lists {}",
			Owner.As_Str()
		);
	}

	let Rust = Render::Rust();

	syn::parse_file(&Rust)
		.expect("ObjectOwnership Rust projection parses as one Rust file");

	for Row in Table::Rows {
		assert!(
			Rust.contains(&format!("pub const {}: &str", Row.Symbol)),
			"Rust projection declares {}",
			Row.Symbol
		);
	}
}

use super::{
	Disposal, Dom, Family, Find, IDShape, OwnerRole, Registration, Render,
	Table, Validate,
};
