//! # Transport::Policy::Vocabulary::Cancellation: how an in-flight operation is cancelled

/// How an in-flight operation is cancelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Vine's `CancelOperation`/`Cancel` RPC carrying the request identifier.
	gRPCCancel,

	/// Tauri's `Cancel` envelope carrying `CorrelationID` and `Reason`.
	TauriCancelEnvelope,

	/// No Land-level cancellation; the upstream protocol owns it.
	None,
}

/// Every cancellation strategy in table order.
#[path = "Cancellation/All.rs"]
pub mod All;

/// Canonical cancellation spelling.
#[path = "Cancellation/As_Str.rs"]
pub mod As_Str;
