//! # Transport::Selector::Build::DefaultPriorityOrder: gets the default priority order based on environment

impl super::super::Struct {

	/// Gets the default priority order based on environment.
	pub(super) fn DefaultPriorityOrder() -> Vec<Type::Enum> {
		let mut Order = Vec::new();

		#[cfg(target_arch = "wasm32")]
		{
			Order.push(Type::Enum::WASM);

			Order.push(Type::Enum::gRPC);
		}

		#[cfg(not(target_arch = "wasm32"))]
		{
			Order.push(Type::Enum::IPC);

			Order.push(Type::Enum::gRPC);
		}

		Order
	}
}

use crate::Transport::Type;
