//! # Transport::Selector::Rank::EstimateLatencyMilliseconds: estimates typical latency for a transport type in milliseconds

impl super::super::Struct {

	/// Estimates typical latency for a transport type in milliseconds.
	pub(super) fn EstimateLatencyMilliseconds(
		&self,

		TransportKind:Type::Enum,
	) -> u64 {
		match TransportKind {
			Type::Enum::IPC => 1,

			Type::Enum::gRPC => 5,

			Type::Enum::WASM => 20,

			Type::Enum::Unknown => u64::MAX,
		}
	}
}

use crate::Transport::Type;
