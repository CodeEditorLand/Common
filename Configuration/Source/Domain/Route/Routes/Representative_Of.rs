//! # Route::Routes::Representative_Of: representative Wind route id for one preset

/// The representative Wind route id for one preset; unknown names fall back to
/// `R3`.
pub fn Fn(Name: &str) -> &'static str {
	super::Representative::Const
		.iter()
		.find(|Each| Each.0 == Name)
		.map(|Each| Each.1)
		.unwrap_or("R3")
}
