//! # Transport::Policy::Row::TransportCarrierPolicy: one carrier policy row

/// One carrier's policy row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The carrier.
	pub TransportCarrier: TransportCarrier::Enum,

	/// How the carrier frames messages.
	pub Framing: Framing::Enum,

	/// Which envelope schema the carrier carries.
	pub Envelope: EnvelopeKind::Enum,

	/// How responses are correlated.
	pub Correlation: Correlation::Enum,

	/// How in-flight work is cancelled.
	pub Cancellation: Cancellation::Enum,

	/// What error payload the carrier returns.
	pub ErrorShape: ErrorShape::Enum,

	/// What a slow consumer sees.
	pub Backpressure: Backpressure::Enum,

	/// Backpressure capacity in frames or messages; zero only for `None`.
	pub Capacity: u32,

	/// How repeated notifications may be folded.
	pub Coalescing: Coalescing::Enum,
}

/// Every carrier policy row in `Vocabulary::TransportCarrier::Enum::All` order.
#[path = "TransportCarrierPolicy/Table.rs"]
pub mod Table;

use super::super::Vocabulary::{
	Backpressure,
	Cancellation,
	Coalescing,
	Correlation,
	EnvelopeKind,
	ErrorShape,
	Framing,
	TransportCarrier,
};
