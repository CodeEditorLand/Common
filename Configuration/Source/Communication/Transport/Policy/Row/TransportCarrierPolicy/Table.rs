//! # Transport::Policy::Row::TransportCarrierPolicy::Table: every carrier policy row in `Vocabulary::TransportCarrier::Enum::All` order

/// Every carrier policy row in `Vocabulary::TransportCarrier::Enum::All` order.
pub const Const: &[Struct] = &[
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Framing: Framing::Enum::gRPCLengthPrefixed,

		Envelope: EnvelopeKind::Enum::Vine,

		Correlation: Correlation::Enum::RequestIdentifier,

		Cancellation: Cancellation::Enum::gRPCCancel,

		ErrorShape: ErrorShape::Enum::RPCError,

		Backpressure: Backpressure::Enum::Bounded,

		Capacity: 1024,

		Coalescing: Coalescing::Enum::Bounded,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::WebSocket,

		Framing: Framing::Enum::StructuredMessage,

		Envelope: EnvelopeKind::Enum::JSONRPC,

		Correlation: Correlation::Enum::NumericID,

		Cancellation: Cancellation::Enum::None,

		ErrorShape: ErrorShape::Enum::JSONError,

		Backpressure: Backpressure::Enum::Bounded,

		Capacity: 4096,

		Coalescing: Coalescing::Enum::None,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::MessagePort,

		Framing: Framing::Enum::StructuredMessage,

		Envelope: EnvelopeKind::Enum::OpaqueBytes,

		Correlation: Correlation::Enum::None,

		Cancellation: Cancellation::Enum::None,

		ErrorShape: ErrorShape::Enum::OpaqueBytes,

		Backpressure: Backpressure::Enum::None,

		Capacity: 0,

		Coalescing: Coalescing::Enum::None,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Framing: Framing::Enum::StructuredMessage,

		Envelope: EnvelopeKind::Enum::Tauri,

		Correlation: Correlation::Enum::CorrelationID,

		Cancellation: Cancellation::Enum::TauriCancelEnvelope,

		ErrorShape: ErrorShape::Enum::StructuredError,

		Backpressure: Backpressure::Enum::DropOldest,

		Capacity: 1024,

		Coalescing: Coalescing::Enum::None,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::Stdio,

		Framing: Framing::Enum::LengthPrefixed,

		Envelope: EnvelopeKind::Enum::OpaqueBytes,

		Correlation: Correlation::Enum::None,

		Cancellation: Cancellation::Enum::None,

		ErrorShape: ErrorShape::Enum::OpaqueBytes,

		Backpressure: Backpressure::Enum::None,

		Capacity: 0,

		Coalescing: Coalescing::Enum::None,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::IPC,

		Framing: Framing::Enum::LengthPrefixed,

		Envelope: EnvelopeKind::Enum::JSONMessage,

		Correlation: Correlation::Enum::MessageID,

		Cancellation: Cancellation::Enum::None,

		ErrorShape: ErrorShape::Enum::StructuredError,

		Backpressure: Backpressure::Enum::None,

		Capacity: 0,

		Coalescing: Coalescing::Enum::None,
	},
];

use super::{
	super::super::Vocabulary::{
		Backpressure,
		Cancellation,
		Coalescing,
		Correlation,
		EnvelopeKind,
		ErrorShape,
		Framing,
		TransportCarrier,
	},
	Struct,
};
