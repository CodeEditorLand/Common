use super::{Dom, Family, Find, IDShape, Project, Render, Table, Validate};

#[test]
fn Provider_Registration_Families_Use_Ownership_Slugs() {
	for Row in crate::Provider::Registration::Rows {
		let Ownership = Find::By_Slug(Row.Name)
			.unwrap_or_else(|| panic!("provider family {} has no ownership row", Row.Name));

		assert_eq!(Ownership.Family.As_Str(), Row.Name);
	}
}

#[test]
fn Ownership_And_Provider_Rows_Project_To_Valid_Surface_Descriptors() {
	let Ownership = Project::Fn();

	assert_eq!(Ownership.len(), Table::Rows.len());

	Project::Validate().expect("ownership descriptors validate");

	let Provider = crate::Provider::Projection::Fn();

	assert_eq!(Provider.len(), crate::Provider::Registration::Rows.len());

	crate::Provider::Projection::Validate().expect("provider descriptors validate");

	assert_eq!(Provider.len(), 12);

	for Row in &Provider {
		assert!(
			Ownership.iter().any(|Owned| Owned.Family == Row.Family),
			"provider family {} has an ownership descriptor",
			Row.Family
		);
	}

	let mut IDs:Vec<&str> = Ownership
		.iter()
		.chain(Provider.iter())
		.map(|Row| Row.ID.as_str())
		.collect();

	IDs.sort();

	IDs.dedup();

	assert_eq!(IDs.len(), Ownership.len() + Provider.len());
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

	assert!(Validate::Table(Truncated).is_err());
}

#[test]
fn Render_Emits_Every_Family_And_Helper() {
	let Rust = Render::Rust();

	assert!(
		Rust.contains(&format!(
			"pub const Count:usize = {};",
			Table::Rows.len()
		))
	);

	let TypeScript = Render::TypeScript();

	assert!(TypeScript.contains("export const ObjectOwnershipRows"));

	assert!(TypeScript.contains("export const AuditObjectOwnershipDomHandles"));

	assert!(TypeScript.contains("export const ParseObjectOwnershipDomID"));

	for Row in Table::Rows {
		assert!(Rust.contains(&format!(
			"pub const {}:&str = \"{}\";",
			Row.Symbol,
			Row.Family.As_Str()
		)));

		assert!(TypeScript.contains(&format!("Symbol: \"{}\"", Row.Symbol)));
	}
}
