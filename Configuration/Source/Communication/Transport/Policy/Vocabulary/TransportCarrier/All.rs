//! # Transport::Policy::Vocabulary::TransportCarrier::All: every carrier in table order

impl super::Enum {
	/// Every carrier in table order.
	pub const All: &'static [super::Enum] = &[
		super::Enum::gRPC,
		super::Enum::WebSocket,
		super::Enum::MessagePort,
		super::Enum::TauriIPC,
		super::Enum::Stdio,
		super::Enum::IPC,
	];
}
