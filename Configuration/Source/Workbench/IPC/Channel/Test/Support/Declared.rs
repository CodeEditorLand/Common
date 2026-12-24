//! # IPC::Channel::Test::Support::Declared: the declaration as (Variant, Wire) pairs

use crate::IPC::Channel::Enum;

/// The declaration as `(Variant, Wire)` pairs, in source order.
pub(crate) fn Fn() -> Vec<(String, String)> {
	Enum::All()
		.iter()
		.map(|Variant| {
			(Variant.Name().to_string(), Variant.AsStr().to_string())
		})
		.collect()
}
