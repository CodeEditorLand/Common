//! # Common::ObjectOwnership::Find: resolve a family row
//!
//! ## Contract
//!
//! - `Fn(Family) -> Option<&'static Row>`: the authored row for one family.
//! - `By_Slug(Slug) -> Option<&'static Row>`: resolves a stable kebab slug and
//!   then looks the row up.
//!
//! ## Limits
//!
//! - Static table lookup only; every family in `Family::Enum::ALL` has exactly
//!   one row (enforced by `Validate::Table`).

use super::{
	Family::ObjectOwnershipFamilyEnumType as Family,
	Row::Row,
	Table::Rows,
};

/// Returns the authored row for `Family`.
pub fn Fn(Family: Family) -> Option<&'static Row> {
	Rows.iter().find(|Row| Row.Family == Family)
}

/// Returns the authored row for a stable family slug.
pub fn By_Slug(Slug: &str) -> Option<&'static Row> {
	Family::From_Str(Slug).and_then(Fn)
}
