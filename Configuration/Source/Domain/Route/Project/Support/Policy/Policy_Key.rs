//! # Project::Support::Policy::Policy_Key: The `PolicyRules` property key for one closed route policy.

/// The `PolicyRules` property key for one closed route policy.
pub(in crate::Domain::Route::Project) fn Fn(Policy: Routes::PolicyKind::Enum) -> String {
	let Binding = Policy_Binding::Fn(Policy);

	String::from(Binding.strip_suffix("Policy").unwrap_or(Binding))
}

use crate::Domain::Route::Routes;
use super::{Policy_Binding};
