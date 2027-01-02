//! # Route::Routes::Rows: every route row in canonical order

/// Every route row `(Name, Policy)` in canonical order: the 52 numbered rows
/// then the 35 named rows.
pub fn Fn() -> Vec<(&'static str, super::PolicyKind::Enum)> {
	super::Const::Const
		.iter()
		.map(|Row| (Row.ID, Row.Policy))
		.chain(super::Named_Rows::Const.iter().map(|Row| (Row.Name, Row.Policy)))
		.collect()
}
