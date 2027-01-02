//! # Transport::Policy::Vocabulary::Correlation: how a response is matched to its request

/// How a response is matched to its request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Vine's numeric `request_identifier`.
	RequestIdentifier,

	/// Tauri's string `correlationID` sibling.
	CorrelationID,

	/// WebSocket's numeric `id`.
	NumericID,

	/// Grove's `message_id`.
	MessageID,

	/// No Land-level correlation; the upstream protocol owns it.
	None,
}

/// Every correlation strategy in table order.
#[path = "Correlation/All.rs"]
pub mod All;

/// Canonical correlation spelling.
#[path = "Correlation/As_Str.rs"]
pub mod As_Str;
