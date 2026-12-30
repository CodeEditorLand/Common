use super::{Dom, Family, Find, IDShape, Render, Table, Validate};

#[test]
fn Provider_Registration_Families_Use_Ownership_Slugs() {
	for Row in crate::Provider::Registration::Rows {
		let Ownership = Find::By_Slug(Row.Name)
			.unwrap_or_else(|| panic!("provider family {} has no ownership row", Row.Name));

		assert_eq!(Ownership.Family.As_Str(), Row.Name);
	}
}

#[test]
fn Authored_Table_Validates_And_Covers_Every_Family() {
	Validate::Table(Table::Rows).expect("authored table validates");

	for Family in Family::Enum::ALL {
		assert!(Find::Fn(*Family).is_some(), "missing row for {Family}");
	}

	assert_eq!(
		Find::By_Slug("scm-provider").map(|Row| Row.Family),
		Some(Family::Enum::SCMProvider)
	);

	assert!(Find::By_Slug("no-such-family").is_none());
}

#[test]
fn Dom_Handles_Round_Trip_For_Every_Row() {
	for Row in Table::Rows {
		let ID = match Row.ID_Shape {
			IDShape::Enum::NumericHandle => "42",

			IDShape::Enum::StableIdentifier | IDShape::Enum::Mixed => {
				"object-42"
			},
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

#[test]
fn Duplicate_Prefix_And_Missing_Family_Are_Refused() {
	let mut Duplicated = Table::Rows.to_vec();

	Duplicated[1].Dom_Prefix = Duplicated[0].Dom_Prefix;

	assert!(Validate::Table(&Duplicated).is_err());

	let Truncated = &Table::Rows[..Table::Rows.len() - 1];

