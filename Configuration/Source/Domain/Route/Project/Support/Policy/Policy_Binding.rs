//! # Project::Support::Policy::Policy_Binding: Maps one closed route policy to Cocoon's policy module binding.

/// Maps one closed route policy to Cocoon's policy module binding.
pub(in crate::Domain::Route::Project) fn Fn(Policy: Routes::PolicyKind::Enum) -> &'static str {
	match Policy {
		Routes::PolicyKind::Enum::Disabled => "DisabledPolicy",

		Routes::PolicyKind::Enum::Loopback => "LoopbackPolicy",

		Routes::PolicyKind::Enum::Bridge => "BridgePolicy",

		Routes::PolicyKind::Enum::Remote => "RemotePolicy",
	}
}

use crate::Domain::Route::Routes;
