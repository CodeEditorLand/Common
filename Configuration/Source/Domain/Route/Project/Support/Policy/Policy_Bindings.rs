//! # Project::Support::Policy::Policy_Bindings: The unique policy module bindings used by `Routes::Rows::Fn()`, sorted.

/// The unique policy module bindings used by `Routes::Rows::Fn()`, sorted.
pub(in crate::Domain::Route::Project) fn Fn() -> Vec<&'static str> {
	let mut Bindings: Vec<&'static str> = Vec::new();

	for (_, Policy) in Routes::Rows::Fn() {
		let Binding = Policy_Binding::Fn(Policy);

		if !Bindings.contains(&Binding) {
			Bindings.push(Binding);
		}
	}

	Bindings.sort_unstable();

	Bindings
}

use crate::Domain::Route::Routes;
use super::{Policy_Binding};
