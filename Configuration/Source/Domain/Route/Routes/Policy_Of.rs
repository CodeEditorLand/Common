//! # Route::Routes::Policy_Of: closed route policy for one row

/// Closed route policy for one numbered route, variant, preset or alias.
pub fn Fn(Name: &str) -> Option<super::PolicyKind::Enum> {
	if let Some(Row) = super::Find::Fn(Name) {
		return Some(Row.Policy);
	}

	super::Find_Named::Fn(Name).map(|Row| Row.Policy)
}
