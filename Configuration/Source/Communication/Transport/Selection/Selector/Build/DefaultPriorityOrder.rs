//! # Transport::Selector::Build::DefaultPriorityOrder: gets the default priority order based on environment

impl super::super::SelectionSelectorRow {

	/// Gets the default priority order based on environment.
	pub(super) fn DefaultPriorityOrder() -> Vec<Type::TransportMessageEnum> {
		let mut Order = Vec::new();

		#[cfg(target_arch = "wasm32")]
		{
			Order.push(Type::TransportMessageEnum::WASM);

			Order.push(Type::TransportMessageEnum::gRPC);
		}

		#[cfg(not(target_arch = "wasm32"))]
		{
			Order.push(Type::TransportMessageEnum::IPC);

			Order.push(Type::TransportMessageEnum::gRPC);
		}

		Order
	}
}

use crate::Transport::Type;
