//! # Transport::Policy::Vocabulary::TransportCarrier: one transport carrier

/// One transport carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Native or web gRPC through the Vine envelope protocol.
	gRPC,

	/// Structured JSON messages over a WebSocket.
	WebSocket,

	/// Message-oriented bytes over a `MessagePort`.
	MessagePort,

	/// Tauri invoke arguments and Tauri events.
	TauriIPC,

	/// Length-prefixed bytes over child stdin/stdout.
	Stdio,

	/// Length-prefixed JSON `TransportMessage` frames over a socket or pipe.
	IPC,
}

/// Every carrier in table order.
#[path = "TransportCarrier/All.rs"]
pub mod All;

/// Canonical carrier spelling.
#[path = "TransportCarrier/As_Str.rs"]
pub mod As_Str;
