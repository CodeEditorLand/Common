//! # Agent::Directory::Policy::Create: The matching rule's `Create` and `Toggle`, or `(false, "")`

/// The matching rule's `Create` and `Toggle`, or `(false, "")`.
pub fn Fn(Family:&str, Source:&str) -> (bool, &'static str) {
	match super::super::Table::Rules::Const
		.iter()
		.find(|Each| Each.Family == Family && Each.Source == Source)
	{
		Some(Each) => (Each.super::Create::Fn, Each.Toggle),

		None => (false, ""),
	}
}
