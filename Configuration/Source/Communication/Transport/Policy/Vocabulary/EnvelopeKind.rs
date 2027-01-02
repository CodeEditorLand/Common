//! # Transport::Policy::Vocabulary::EnvelopeKind: which envelope schema a carrier carries

/// Which envelope schema a carrier carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Vine's `Envelope` oneof over `GenericRequest`/`GenericResponse`/
	/// `GenericNotification`/`CancelOperationRequest`.
	Vine,

	/// A JSON-RPC-style `{ id, method, params }` / `{ id, result, error }`
	/// message.
	JSONRPC,

	/// Tauri's `{ correlationID, method, params }` request, event and cancel
	/// envelopes.
	Tauri,

	/// Grove's JSON `TransportMessage` wrapper.
	JSONMessage,

	/// Upstream VS Code's opaque byte protocol.
	OpaqueBytes,
}

/// Every envelope kind in table order.
#[path = "EnvelopeKind/All.rs"]
pub mod All;

/// Canonical envelope kind spelling.
#[path = "EnvelopeKind/As_Str.rs"]
pub mod As_Str;
