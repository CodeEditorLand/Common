//! # Transport::Selector::Rank::EstimateLatencyMilliseconds: estimates typical latency for a transport type in milliseconds

impl super::super::SelectionSelectorRow {

	/// Estimates typical latency for a transport type in milliseconds.
	pub(super) fn EstimateLatencyMilliseconds(
		&self,

		TransportKind:Type::TransportMessageEnum,
	) -> u64 {
		match TransportKind {
			Type::TransportMessageEnum::IPC => 1,

			Type::TransportMessageEnum::gRPC => 5,

			Type::TransportMessageEnum::WASM => 20,

			Type::TransportMessageEnum::Unknown => u64::MAX,
		}
	}
}

use crate::Transport::Type;
