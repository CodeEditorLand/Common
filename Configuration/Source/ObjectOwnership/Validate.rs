//! # Common::ObjectOwnership::Validate: uniqueness and completeness gates for the family table
//!
//! ## Contract
//!
//! - `Table(Rows) -> Result<(), String>`: validates the authored per-object
//!   ownership family table: every family in `Family::Enum::ALL` has exactly
//!   one row; symbols are unique and non-empty; authorities, docs, DOM
//!   attributes and runtime registry paths/symbols/roles are non-empty; DOM
//!   prefixes are valid, unique and mutually unambiguous (no prefix starts with
//!   another); every row has at least one runtime registry; and the sample id
//!   for the row's shape produces a DOM handle that parses back to the id.
//! - Refuses the first fault with a message naming the family and the fault.
//!
//! ## Limits
//!
//! - Runtime registry file existence and symbol presence are checked by the
//!   `Maintain Codegen ObjectOwnership` generator and the `object-ownership`
//!   validator, which have the repository root; this table validation is pure.

use bbtree::unsync::BBTreeSet;

use super::{
	Disposal::ObjectOwnershipDisposalEnum as Disposal,
	Dom,
	Family::ObjectOwnershipFamilyEnumType as Family,
	IDShape::ObjectOwnershipIDShapeEnum as IDShape,
	OwnerRole::ObjectOwnershipOwnerRoleEnum as OwnerRole,
	Registration::ObjectOwnershipRegistrationEnum as Registration,
	Row::Row,
};

/// Validates the authored per-object ownership family table.
pub fn Table(Rows:&[Row]) -> Result<(), String> {

	let mut Families:BBTreeSet<Family> = BBTreeSet::new();

	let mut Symbols:BBTreeSet<&'static str> = BBTreeSet::new();

	let mut Prefixes:BBTreeSet<&'static str> = BBTreeSet::new();

	for Row in Rows {
		if !Families.insert(Row.Family) {
			return Err(format!("duplicate family {}", Row.Family.As_Str()));
		}

		if Row.Symbol.is_empty() || !Symbols.insert(Row.Symbol) {
			return Err(format!(
				"family {} has an empty or duplicate symbol `{}`",

				Row.Family.As_Str(),

				Row.Symbol
			));
		}

		if Row.Authority.trim().is_empty() {
			return Err(format!(
				"family {} has an empty authority",

				Row.Family.As_Str()
			));
		}

		if Row.Docs.trim().is_empty() {
			return Err(format!(
				"family {} has empty docs",

				Row.Family.As_Str()
			));
		}

		if Row.Dom_Attribute.trim().is_empty() {
			return Err(format!(
				"family {} has an empty DOM attribute",

				Row.Family.As_Str()
			));
		}

		if !Dom::Prefix_Is_Valid(Row.Dom_Prefix) {
			return Err(format!(
				"family {} has an invalid DOM prefix `{}`",

				Row.Family.As_Str(),

				Row.Dom_Prefix
			));
		}

		if !Prefixes.insert(Row.Dom_Prefix) {
			return Err(format!(
				"family {} has a duplicate DOM prefix `{}`",

				Row.Family.As_Str(),

				Row.Dom_Prefix
			));
		}

		if Row.Runtime_Registries.is_empty() {
			return Err(format!(
				"family {} names no runtime registry",

				Row.Family.As_Str()
			));
		}

		for Registry in Row.Runtime_Registries {
			if Registry.Path.trim().is_empty()

				|| Registry.Symbol.trim().is_empty()

				|| Registry.Role.trim().is_empty()

			{
				return Err(format!(
					"family {} has an incomplete runtime registry row",

					Row.Family.As_Str()
				));
			}
		}

		let Sample = match Row.ID_Shape {
			IDShape::NumericHandle => "0",

			IDShape::StableIdentifier | IDShape::Mixed => "sample-id",
		};

		if !Dom::Validate_ID(Row, Sample) {
			return Err(format!(
				"family {} refuses its own sample id `{Sample}`",

				Row.Family.As_Str()
			));
		}

		let Handle = Dom::Dom_ID(Row, Sample);

		if Dom::Parse_Dom_ID(Row, &Handle).as_deref() != Some(Sample) {
			return Err(format!(
				"family {} DOM handle `{Handle}` does not round-trip",

				Row.Family.As_Str()
			));
		}

		if !Dom::Validate_Dom_Handle(Row, Sample, &Handle) {
			return Err(format!(
				"family {} DOM handle `{Handle}` fails validation",

				Row.Family.As_Str()
			));
		}

		if !matches!(
			Row.Registration,

			Registration::Exclusive | Registration::Upsert
		) {
			return Err(format!(
				"family {} has an unknown registration policy",

				Row.Family.As_Str()
			));
		}

		if !matches!(
			Row.Disposal,

			Disposal::Explicit | Disposal::OwnerScope | Disposal::SessionScope
		) {
			return Err(format!(
				"family {} has an unknown disposal policy",

				Row.Family.As_Str()
			));
		}

		if !matches!(
			Row.Owner_Role,

			OwnerRole::Extension
				| OwnerRole::StockRenderer
				| OwnerRole::Mountain
				| OwnerRole::Core
				| OwnerRole::Test
		) {
			return Err(format!(
				"family {} has an unknown owner role",

				Row.Family.As_Str()
			));
		}
	}

	for Family in Family::ALL {
		if !Families.contains(Family) {
			return Err(format!("missing family {}", Family.As_Str()));
		}
	}

	let Prefix_List:Vec<&'static str> = Prefixes.iter().copied().collect();

	for (Index, Left) in Prefix_List.iter().enumerate() {
		for Right in Prefix_List.iter().skip(Index + 1) {
			if (*Left).starts_with(*Right) || (*Right).starts_with(*Left) {
				return Err(format!(
					"ambiguous DOM prefixes `{Left}` and `{Right}`"
				));
			}
		}
	}

	Ok(())
}
