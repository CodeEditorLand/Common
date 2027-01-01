//! # Transport::Policy: the one authored transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy
//!
//! ## Contract
//!
//! - `TransportCarrier`: the closed transport set `gRPC`, `WebSocket`,
//!   `MessagePort`, `TauriIPC`, `Stdio` and `IPC`.
//! - `TransportCarrierPolicy`: one row per carrier naming its framing, envelope
//!   kind, correlation strategy, cancellation strategy, error shape,
//!   backpressure mode and capacity, and coalescing mode.
//! - `EnvelopeField`: one row per `(TransportCarrier, FieldRole)` naming the
//!   wire field and its type; `MessagePort` and `Stdio` carry upstream opaque
//!   bytes and declare no Land envelope fields.
//! - `CoalescingPolicy`: one row per coalescable renderer channel naming the
//!   bounded merge window, capacity and flush ceilings.
//! - `Limits`: the one authored set of frame, queue, budget and timeout numbers
//!   consumed by the carrier adapters.
//! - `Channel_Policy` rows are projected from the Common IPC channel registry
//!   by Common's build script; this module owns the carrier, envelope and
//!   coalescing tables and the pure renderers for both projections.
//! - `Validate` refuses a missing/duplicate carrier or role, an inconsistent
//!   capacity, an empty field or channel, and a non-positive limit.
//! - `Render_Rust`, `Render_TypeScript_Policy`, `Render_TypeScript` and
//!   `Render_TypeScript_Constants`: pure functions of this table plus the
//!   channel wires; Common's build script writes the checked-in projections and
//!   reruns when this file or the channel registry changes. The TypeScript
//!   projection is split into a compact carrier/envelope-field/coalescing
//!   `TransportPolicy/Policy.ts` module, the main `TransportPolicy.ts` channel
//!   projection that re-exports it, and the compact scalar-constant
//!   `TransportPolicy/Constants.ts` module re-exported by the main projection.
//!   The Rust projection packs `CHANNEL_POLICIES` through a shared channel-wire
//!   array, one const `Build_Channels` builder and a sorted `u16` index for
//!   `ResolveChannel`; the TypeScript projection emits the same wire array and
//!   sorted index and maps the policy rows from it. The Rust carrier,
//!   envelope-field and coalescing tables use packed `u16`/`u32` columns, one
//!   shared `STRINGS` pool over the envelope field/type and coalescing channel
//!   names, `Text` and const `Build_TransportCarriers` /
//!   `Build_Envelope_Fields` / `Build_Coalescing` builders; the TypeScript
//!   carrier, envelope-field and coalescing tables emit positional column
//!   tuples and map them to the exported row arrays; `ResolveField` and
//!   `ResolveCoalescing` binary-search their sorted index arrays.
//!
//! ## Limits
//!
//! - Pure rendering only: no I/O, no clock, no serialization crate; string
//!   literals escape through `Hosted::Escape::Rust::Fn`, and the build script
//!   owns reading the channel registry and writing the projections.
//! - A policy row declares the contract; carrier adapters still own the I/O
//!   loop, and `MessagePort`/`Stdio` framing remains upstream VS Code's opaque
//!   byte protocol.
//!
//! Because: framing constants, correlation field names, queue capacities,
//! coalescing ceilings and cancellation field names were repeated in Wind,
//! Mountain, Grove, Vine and Cocoon; one authored table plus one generated
//! projection keeps every carrier on the same policy.

/// Schema identifier stamped into both projections.
pub const Schema: &str = "Land.TransportPolicy/1";

/// Version stamped into both projections.
pub const Version: &str = "1.0.0";

/// Authored owner of the policy table.
pub const Owner: &str = "Common::Transport::Policy";

/// One transport carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransportCarrier {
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

impl TransportCarrier {
	/// Every carrier in table order.
	pub const All: &'static [TransportCarrier] = &[
		TransportCarrier::gRPC,
		TransportCarrier::WebSocket,
		TransportCarrier::MessagePort,
		TransportCarrier::TauriIPC,
		TransportCarrier::Stdio,
		TransportCarrier::IPC,
	];

	/// Canonical carrier spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			TransportCarrier::gRPC => "gRPC",

			TransportCarrier::WebSocket => "WebSocket",

			TransportCarrier::MessagePort => "MessagePort",

			TransportCarrier::TauriIPC => "TauriIPC",

			TransportCarrier::Stdio => "stdio",

			TransportCarrier::IPC => "IPC",
		}
	}
}

/// How one carrier frames a message on its byte stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Framing {
	/// One flag byte, a 4-byte big-endian length, then the body (gRPC).
	gRPCLengthPrefixed,

	/// A 4-byte big-endian length header, then the body.
	LengthPrefixed,

	/// One message per carrier send; no Land length prefix.
	StructuredMessage,
}

impl Framing {
	/// Every framing in table order.
	pub const All: &'static [Framing] = &[
		Framing::gRPCLengthPrefixed,
		Framing::LengthPrefixed,
		Framing::StructuredMessage,
	];

	/// Canonical framing spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Framing::gRPCLengthPrefixed => "gRPCLengthPrefixed",

			Framing::LengthPrefixed => "lengthPrefixed",

			Framing::StructuredMessage => "structuredMessage",
		}
	}
}

/// Which envelope schema a carrier carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnvelopeKind {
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

impl EnvelopeKind {
	/// Every envelope kind in table order.
	pub const All: &'static [EnvelopeKind] = &[
		EnvelopeKind::Vine,
		EnvelopeKind::JSONRPC,
		EnvelopeKind::Tauri,
		EnvelopeKind::JSONMessage,
		EnvelopeKind::OpaqueBytes,
	];

	/// Canonical envelope kind spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			EnvelopeKind::Vine => "vine",

			EnvelopeKind::JSONRPC => "JSONRPC",

			EnvelopeKind::Tauri => "tauri",

			EnvelopeKind::JSONMessage => "JSONMessage",

			EnvelopeKind::OpaqueBytes => "opaqueBytes",
		}
	}
}

/// How a response is matched to its request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Correlation {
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

impl Correlation {
	/// Every correlation strategy in table order.
	pub const All: &'static [Correlation] = &[
		Correlation::RequestIdentifier,
		Correlation::CorrelationID,
		Correlation::NumericID,
		Correlation::MessageID,
		Correlation::None,
	];

	/// Canonical correlation spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Correlation::RequestIdentifier => "requestIdentifier",

			Correlation::CorrelationID => "correlationID",

			Correlation::NumericID => "numericID",

			Correlation::MessageID => "messageID",

			Correlation::None => "none",
		}
	}
}

/// How an in-flight operation is cancelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cancellation {
	/// Vine's `CancelOperation`/`Cancel` RPC carrying the request identifier.
	gRPCCancel,

	/// Tauri's `Cancel` envelope carrying `CorrelationID` and `Reason`.
	TauriCancelEnvelope,

	/// No Land-level cancellation; the upstream protocol owns it.
	None,
}

impl Cancellation {
	/// Every cancellation strategy in table order.
	pub const All: &'static [Cancellation] = &[
		Cancellation::gRPCCancel,
		Cancellation::TauriCancelEnvelope,
		Cancellation::None,
	];

	/// Canonical cancellation spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Cancellation::gRPCCancel => "gRPCCancel",

			Cancellation::TauriCancelEnvelope => "tauriCancelEnvelope",

			Cancellation::None => "none",
		}
	}
}

/// The error payload a carrier returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorShape {
	/// Vine's `RPCError { code, message, data }`.
	RPCError,

	/// A JSON-RPC-style `error` field.
	JSONError,

	/// A structured transport error object.
	StructuredError,

	/// Upstream VS Code's opaque error bytes.
	OpaqueBytes,
}

impl ErrorShape {
	/// Every error shape in table order.
	pub const All: &'static [ErrorShape] = &[
		ErrorShape::RPCError,
		ErrorShape::JSONError,
		ErrorShape::StructuredError,
		ErrorShape::OpaqueBytes,
	];

	/// Canonical error shape spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			ErrorShape::RPCError => "rpcError",

			ErrorShape::JSONError => "JSONError",

			ErrorShape::StructuredError => "structuredError",

			ErrorShape::OpaqueBytes => "opaqueBytes",
		}
	}
}

/// What a slow consumer sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Backpressure {
	/// Bounded queue; admission refuses or waits at capacity.
	Bounded,

	/// Bounded queue; the oldest entry is evicted at capacity.
	DropOldest,

	/// No Land-level queue bound.
	None,
}

impl Backpressure {
	/// Every backpressure mode in table order.
	pub const All: &'static [Backpressure] =
		&[Backpressure::Bounded, Backpressure::DropOldest, Backpressure::None];

	/// Canonical backpressure spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Backpressure::Bounded => "bounded",

			Backpressure::DropOldest => "dropOldest",

			Backpressure::None => "none",
		}
	}
}

/// How repeated notifications may be folded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coalescing {
	/// Merge consecutive events with the same key inside one bounded window.
	MergeByKey,

	/// A bounded notification queue folds batches before delivery.
	Bounded,

	/// No Land-level coalescing.
	None,
}

impl Coalescing {
	/// Every coalescing mode in table order.
	pub const All: &'static [Coalescing] =
		&[Coalescing::MergeByKey, Coalescing::Bounded, Coalescing::None];

	/// Canonical coalescing spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Coalescing::MergeByKey => "mergeByKey",

			Coalescing::Bounded => "bounded",

			Coalescing::None => "none",
		}
	}
}

/// The semantic role of one envelope field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldRole {
	/// Request/response correlation identifier.
	Correlation,

	/// Cancellation correlation identifier.
	CancelCorrelation,

	/// Method or operation name.
	Method,

	/// Request parameters or payload bytes.
	Parameters,

	/// Response result bytes.
	Result,

	/// Error payload.
	Error,

	/// Typed request-origin provenance.
	Origin,

	/// Envelope payload kind.
	Kind,

	/// Cancel envelope type.
	Type,

	/// Cancellation reason.
	Reason,

	/// Tombstone registry channel.
	Channel,

	/// Grove message type.
	MessageType,

	/// Grove message identifier.
	MessageID,

	/// Grove message timestamp.
	Timestamp,

	/// Grove message payload.
	Payload,

	/// Grove optional metadata.
	Metadata,

	/// Vine request identifier.
	RequestIdentifier,

	/// Vine stream channel identifier.
	ChannelID,

	/// Vine request arm.
	Request,

	/// Vine response arm.
	Response,

	/// Vine notification arm.
	Notification,

	/// Vine cancel arm.
	Cancel,

	/// Error code.
	Code,

	/// Error message.
	Message,

	/// Error data bytes.
	Data,

	/// Request parameter bytes.
	Parameter,

	/// Request identifier to cancel.
	RequestIdentifierToCancel,
}

impl FieldRole {
	/// Every field role in table order.
	pub const All: &'static [FieldRole] = &[
		FieldRole::Correlation,
		FieldRole::CancelCorrelation,
		FieldRole::Method,
		FieldRole::Parameters,
		FieldRole::Result,
		FieldRole::Error,
		FieldRole::Origin,
		FieldRole::Kind,
		FieldRole::Type,
		FieldRole::Reason,
		FieldRole::Channel,
		FieldRole::MessageType,
		FieldRole::MessageID,
		FieldRole::Timestamp,
		FieldRole::Payload,
		FieldRole::Metadata,
		FieldRole::RequestIdentifier,
		FieldRole::ChannelID,
		FieldRole::Request,
		FieldRole::Response,
		FieldRole::Notification,
		FieldRole::Cancel,
		FieldRole::Code,
		FieldRole::Message,
		FieldRole::Data,
		FieldRole::Parameter,
		FieldRole::RequestIdentifierToCancel,
	];

	/// Canonical field role spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			FieldRole::Correlation => "correlation",

			FieldRole::CancelCorrelation => "cancelCorrelation",

			FieldRole::Method => "method",

			FieldRole::Parameters => "parameters",

			FieldRole::Result => "result",

			FieldRole::Error => "error",

			FieldRole::Origin => "origin",

			FieldRole::Kind => "kind",

			FieldRole::Type => "type",

			FieldRole::Reason => "reason",

			FieldRole::Channel => "channel",

			FieldRole::MessageType => "messageType",

			FieldRole::MessageID => "messageID",

			FieldRole::Timestamp => "timestamp",

			FieldRole::Payload => "payload",

			FieldRole::Metadata => "metadata",

			FieldRole::RequestIdentifier => "requestIdentifier",

			FieldRole::ChannelID => "channelID",

			FieldRole::Request => "request",

			FieldRole::Response => "response",

			FieldRole::Notification => "notification",

			FieldRole::Cancel => "cancel",

			FieldRole::Code => "code",

			FieldRole::Message => "message",

			FieldRole::Data => "data",

			FieldRole::Parameter => "parameter",

			FieldRole::RequestIdentifierToCancel => "requestIdentifierToCancel",
		}
	}
}

/// One carrier's policy row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransportCarrierPolicy {
	/// The carrier.
	pub TransportCarrier: TransportCarrier,

	/// How the carrier frames messages.
	pub Framing: Framing,

	/// Which envelope schema the carrier carries.
	pub Envelope: EnvelopeKind,

	/// How responses are correlated.
	pub Correlation: Correlation,

	/// How in-flight work is cancelled.
	pub Cancellation: Cancellation,

	/// What error payload the carrier returns.
	pub ErrorShape: ErrorShape,

	/// What a slow consumer sees.
	pub Backpressure: Backpressure,

	/// Backpressure capacity in frames or messages; zero only for `None`.
	pub Capacity: u32,

	/// How repeated notifications may be folded.
	pub Coalescing: Coalescing,
}

/// Every carrier policy row in `TransportCarrier::All` order.
pub const TRANSPORT_CARRIER_POLICIES: &[TransportCarrierPolicy] = &[
	TransportCarrierPolicy {
		TransportCarrier: TransportCarrier::gRPC,

		Framing: Framing::gRPCLengthPrefixed,

		Envelope: EnvelopeKind::Vine,

		Correlation: Correlation::RequestIdentifier,

		Cancellation: Cancellation::gRPCCancel,

		ErrorShape: ErrorShape::RPCError,

		Backpressure: Backpressure::Bounded,

		Capacity: 1024,

		Coalescing: Coalescing::Bounded,
	},
	TransportCarrierPolicy {
		TransportCarrier: TransportCarrier::WebSocket,

		Framing: Framing::StructuredMessage,

		Envelope: EnvelopeKind::JSONRPC,

		Correlation: Correlation::NumericID,

		Cancellation: Cancellation::None,

		ErrorShape: ErrorShape::JSONError,

		Backpressure: Backpressure::Bounded,

		Capacity: 4096,

		Coalescing: Coalescing::None,
	},
	TransportCarrierPolicy {
		TransportCarrier: TransportCarrier::MessagePort,

		Framing: Framing::StructuredMessage,

		Envelope: EnvelopeKind::OpaqueBytes,

		Correlation: Correlation::None,

		Cancellation: Cancellation::None,

		ErrorShape: ErrorShape::OpaqueBytes,

		Backpressure: Backpressure::None,

		Capacity: 0,

		Coalescing: Coalescing::None,
	},
	TransportCarrierPolicy {
		TransportCarrier: TransportCarrier::TauriIPC,

		Framing: Framing::StructuredMessage,

		Envelope: EnvelopeKind::Tauri,

		Correlation: Correlation::CorrelationID,

		Cancellation: Cancellation::TauriCancelEnvelope,

		ErrorShape: ErrorShape::StructuredError,

		Backpressure: Backpressure::DropOldest,

		Capacity: 1024,

		Coalescing: Coalescing::None,
	},
	TransportCarrierPolicy {
		TransportCarrier: TransportCarrier::Stdio,

		Framing: Framing::LengthPrefixed,

		Envelope: EnvelopeKind::OpaqueBytes,

		Correlation: Correlation::None,

		Cancellation: Cancellation::None,

		ErrorShape: ErrorShape::OpaqueBytes,

		Backpressure: Backpressure::None,

		Capacity: 0,

		Coalescing: Coalescing::None,
	},
	TransportCarrierPolicy {
		TransportCarrier: TransportCarrier::IPC,

		Framing: Framing::LengthPrefixed,

		Envelope: EnvelopeKind::JSONMessage,

		Correlation: Correlation::MessageID,

		Cancellation: Cancellation::None,

		ErrorShape: ErrorShape::StructuredError,

		Backpressure: Backpressure::None,

		Capacity: 0,

		Coalescing: Coalescing::None,
	},
];

/// One envelope field row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvelopeField {
	/// The carrier whose envelope declares the field.
	pub TransportCarrier: TransportCarrier,

	/// The semantic role of the field.
	pub Role: FieldRole,

	/// The wire field name.
	pub Field: &'static str,

	/// The wire value type.
	pub Type: &'static str,

	/// Whether the field may be absent.
	pub Optional: bool,
}

/// Every envelope field row in carrier then role order.
pub const ENVELOPE_FIELDS: &[EnvelopeField] = &[
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Request,

		Field: "request",

		Type: "bytes",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Response,

		Field: "response",

		Type: "bytes",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Notification,

		Field: "notification",

		Type: "bytes",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Cancel,

		Field: "cancel",

		Type: "bytes",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::ChannelID,

		Field: "channel_id",

		Type: "number",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::RequestIdentifier,

		Field: "request_identifier",

		Type: "number",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Method,

		Field: "method",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Parameter,

		Field: "parameter",

		Type: "bytes",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Result,

		Field: "result",

		Type: "bytes",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Error,

		Field: "error",

		Type: "message",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Code,

		Field: "code",

		Type: "number",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Message,

		Field: "message",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::Data,

		Field: "data",

		Type: "bytes",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::gRPC,

		Role: FieldRole::RequestIdentifierToCancel,

		Field: "request_identifier_to_cancel",

		Type: "number",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::WebSocket,

		Role: FieldRole::Correlation,

		Field: "id",

		Type: "number",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::WebSocket,

		Role: FieldRole::Method,

		Field: "method",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::WebSocket,

		Role: FieldRole::Parameters,

		Field: "params",

		Type: "array",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::WebSocket,

		Role: FieldRole::Result,

		Field: "result",

		Type: "any",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::WebSocket,

		Role: FieldRole::Error,

		Field: "error",

		Type: "string",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::Correlation,

		Field: "correlationID",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::Method,

		Field: "method",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::Parameters,

		Field: "params",

		Type: "array",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::Origin,

		Field: "Origin",

		Type: "string",

		Optional: true,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::Channel,

		Field: "channel",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::Kind,

		Field: "Kind",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::Type,

		Field: "Type",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::CancelCorrelation,

		Field: "CorrelationID",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::TauriIPC,

		Role: FieldRole::Reason,

		Field: "Reason",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::IPC,

		Role: FieldRole::MessageType,

		Field: "message_type",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::IPC,

		Role: FieldRole::MessageID,

		Field: "message_id",

		Type: "string",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::IPC,

		Role: FieldRole::Timestamp,

		Field: "timestamp",

		Type: "number",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::IPC,

		Role: FieldRole::Payload,

		Field: "payload",

		Type: "bytes",

		Optional: false,
	},
	EnvelopeField {
		TransportCarrier: TransportCarrier::IPC,

		Role: FieldRole::Metadata,

		Field: "metadata",

		Type: "object",

		Optional: true,
	},
];

/// One coalescable channel policy row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoalescingPolicy {
	/// The renderer event channel.
	pub Channel: &'static str,

	/// The merge mode.
	pub Mode: Coalescing,

	/// Maximum pending envelopes before the caller emits inline.
	pub Capacity: u32,

	/// Maximum delay from the first buffered event to its flush.
	pub WindowMilliseconds: u32,

	/// Maximum envelopes folded into one flush pass.
	pub MaxItems: u32,

	/// Maximum estimated payload bytes folded into one flush pass.
	pub MaxBytes: u32,
}

/// Every coalescable renderer channel row.
pub const COALESCING_POLICIES: &[CoalescingPolicy] = &[
	CoalescingPolicy {
		Channel: "sky://decorations/changed",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://diagnostics/changed",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://configuration/changed",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://statusbar/create",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://statusbar/set-entry",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://statusbar/update",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://statusbar/dispose",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://statusbar/dispose-entry",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://statusbar/set-message",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	CoalescingPolicy {
		Channel: "sky://statusbar/dispose-message",

		Mode: Coalescing::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
];

/// gRPC frame header size in bytes (flag plus length).
pub const gRPC_FRAME_HEADER_BYTES: usize = 5;

/// gRPC frame length offset in bytes.
pub const gRPC_FRAME_LENGTH_OFFSET: usize = 1;

/// gRPC frame length width in bytes.
pub const gRPC_FRAME_LENGTH_BYTES: usize = 4;

/// gRPC uncompressed message frame flag.
pub const gRPC_FRAME_FLAG_MESSAGE: u8 = 0;

/// gRPC-Web trailer frame flag.
pub const gRPC_FRAME_FLAG_TRAILERS: u8 = 0x80;

/// Connect end-stream frame flag.
pub const gRPC_FRAME_FLAG_END_STREAM: u8 = 2;

/// Length-prefixed framing header size in bytes.
pub const LENGTH_PREFIX_HEADER_BYTES: usize = 4;

/// gRPC outbound sink capacity per multiplexer.
pub const gRPC_SINK_CAPACITY: usize = 1024;

/// gRPC concurrent connection ceiling.
pub const gRPC_MAX_CONNECTIONS: usize = 100;

/// gRPC concurrent pending request ceiling.
pub const gRPC_MAX_PENDING_REQUESTS: usize = 4096;

/// gRPC concurrent reverse-RPC task ceiling.
pub const gRPC_MAX_REVERSE_TASKS: usize = 64;

/// Largest encoded gRPC message in bytes (4 MiB).
pub const gRPC_MAX_MESSAGE_BYTES: usize = 4 * 1024 * 1024;

/// Default gRPC request timeout in milliseconds.
pub const gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS: u64 = 5_000;

/// Total gRPC connect budget in milliseconds.
pub const gRPC_CONNECT_BUDGET_MILLISECONDS: u64 = 30_000;

/// gRPC accepted-connection slot wait in milliseconds.
pub const gRPC_CONNECTION_TIMEOUT_MILLISECONDS: u64 = 30_000;

/// How long a gRPC cancellation frame may wait for queue capacity.
pub const gRPC_CANCEL_BUDGET_MILLISECONDS: u64 = 1_000;

/// How long a gRPC notification may wait for queue capacity.
pub const gRPC_NOTIFY_BUDGET_MILLISECONDS: u64 = 5_000;

/// Bounded gRPC notification coalescer queue capacity.
pub const gRPC_NOTIFICATION_QUEUE_CAPACITY: usize = 1024;

/// Tauri IPC outbound queue capacity while the connection is down.
pub const TAURI_OUTBOUND_QUEUE_CAPACITY: usize = 1024;

/// Tauri renderer coalescer pending envelope capacity.
pub const TAURI_COALESCE_CAPACITY: usize = 4096;

/// Tauri renderer coalescer flush window in milliseconds.
pub const TAURI_COALESCE_WINDOW_MILLISECONDS: u64 = 8;

/// Tauri renderer coalescer maximum envelopes per flush pass.
pub const TAURI_COALESCE_MAX_ITEMS: usize = 4096;

/// Tauri renderer coalescer maximum estimated payload bytes per flush pass.
pub const TAURI_COALESCE_MAX_BYTES: usize = 8 * 1024 * 1024;

/// Tauri invoke command carrying one request.
pub const TAURI_REQUEST_COMMAND: &str = "MountainIPCInvoke";

/// Tauri invoke command carrying one received message or cancel envelope.
pub const TAURI_RECEIVE_COMMAND: &str = "MountainIPCReceiveMessage";

/// Tauri command and event carrying one framed channel message.
pub const TAURI_CHANNEL_FRAME_COMMAND: &str = "MountainChannelFrame";

/// Tombstone registry channel stamped on a Wind cancel envelope.
pub const TAURI_CANCEL_CHANNEL: &str = "wind";

/// Cancel envelope kind.
pub const TAURI_CANCEL_KIND: &str = "Cancel";

/// Cancel envelope type.
pub const TAURI_CANCEL_TYPE: &str = "cancel";

/// Tauri request correlation field.
pub const TAURI_CORRELATION_FIELD: &str = "correlationID";

/// Tauri request method field.
pub const TAURI_METHOD_FIELD: &str = "method";

/// Tauri request parameters field.
pub const TAURI_PARAMETERS_FIELD: &str = "params";

/// Tauri optional origin field.
pub const TAURI_ORIGIN_FIELD: &str = "Origin";

/// Tauri cancel envelope channel field.
pub const TAURI_CANCEL_CHANNEL_FIELD: &str = "channel";

/// Tauri cancel envelope kind field.
pub const TAURI_CANCEL_KIND_FIELD: &str = "Kind";

/// Tauri cancel envelope type field.
pub const TAURI_CANCEL_TYPE_FIELD: &str = "Type";

/// Tauri cancel envelope correlation field.
pub const TAURI_CANCEL_CORRELATION_FIELD: &str = "CorrelationID";

/// Tauri cancel envelope reason field.
pub const TAURI_CANCEL_REASON_FIELD: &str = "Reason";

/// WebSocket request correlation field.
pub const WEB_SOCKET_ID_FIELD: &str = "id";

/// WebSocket request method field.
pub const WEB_SOCKET_METHOD_FIELD: &str = "method";

/// WebSocket request parameters field.
pub const WEB_SOCKET_PARAMETERS_FIELD: &str = "params";

/// WebSocket response result field.
pub const WEB_SOCKET_RESULT_FIELD: &str = "result";

/// WebSocket response error field.
pub const WEB_SOCKET_ERROR_FIELD: &str = "error";

/// Validate the authored policy tables.
///
/// # Errors
///
/// Returns a refusal naming the first inconsistent row.
pub fn Validate() -> Result<(), String> {
	if Schema.is_empty() || Version.is_empty() || Owner.is_empty() {
		return Err(String::from(
			"transport policy: schema, version and owner must be non-empty",
		));
	}

	if TRANSPORT_CARRIER_POLICIES.len() != TransportCarrier::All.len() {
		return Err(String::from(
			"transport policy: one carrier policy row is required per carrier",
		));
	}

	for (Index, Row) in TRANSPORT_CARRIER_POLICIES.iter().enumerate() {
		if Row.TransportCarrier != TransportCarrier::All[Index] {
			return Err(format!(
				"transport policy: carrier row {} is out of order",
				Row.TransportCarrier.As_Str()
			));
		}

		if Row.Backpressure == Backpressure::None && Row.Capacity != 0 {
			return Err(format!(
				"transport policy: carrier {} has capacity without backpressure",
				Row.TransportCarrier.As_Str()
			));
		}

		if Row.Backpressure != Backpressure::None && Row.Capacity == 0 {
			return Err(format!(
				"transport policy: carrier {} has backpressure without capacity",
				Row.TransportCarrier.As_Str()
			));
		}
	}

	let mut SeenFields: Vec<(TransportCarrier, FieldRole)> = Vec::new();

	for Row in ENVELOPE_FIELDS {
		if Row.Field.is_empty() || Row.Type.is_empty() {
			return Err(format!(
				"transport policy: carrier {} has an empty envelope field",
				Row.TransportCarrier.As_Str()
			));
		}

		if SeenFields.contains(&(Row.TransportCarrier, Row.Role)) {
			return Err(format!(
				"transport policy: carrier {} repeats field role {}",
				Row.TransportCarrier.As_Str(),
				Row.Role.As_Str()
			));
		}

		SeenFields.push((Row.TransportCarrier, Row.Role));
	}

	if COALESCING_POLICIES.is_empty() {
		return Err(String::from(
			"transport policy: at least one coalescing row is required",
		));
	}

	let mut SeenChannels: Vec<&str> = Vec::new();

	for Row in COALESCING_POLICIES {
		if Row.Channel.is_empty() {
			return Err(String::from(
				"transport policy: coalescing channel must be non-empty",
			));
		}

		if SeenChannels.contains(&Row.Channel) {
			return Err(format!(
				"transport policy: coalescing channel {} is repeated",
				Row.Channel
			));
		}

		if Row.Capacity == 0
			|| Row.WindowMilliseconds == 0
			|| Row.MaxItems == 0
			|| Row.MaxBytes == 0
		{
			return Err(format!(
				"transport policy: coalescing channel {} has a zero bound",
				Row.Channel
			));
		}

		SeenChannels.push(Row.Channel);
	}

	if gRPC_FRAME_HEADER_BYTES
		!= gRPC_FRAME_LENGTH_OFFSET + gRPC_FRAME_LENGTH_BYTES
	{
		return Err(String::from(
			"transport policy: gRPC frame header layout is inconsistent",
		));
	}

	if LENGTH_PREFIX_HEADER_BYTES == 0
		|| gRPC_SINK_CAPACITY == 0
		|| gRPC_MAX_CONNECTIONS == 0
		|| gRPC_MAX_PENDING_REQUESTS == 0
		|| gRPC_MAX_REVERSE_TASKS == 0
		|| gRPC_MAX_MESSAGE_BYTES == 0
		|| gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS == 0
		|| gRPC_CONNECT_BUDGET_MILLISECONDS == 0
		|| gRPC_CONNECTION_TIMEOUT_MILLISECONDS == 0
		|| gRPC_CANCEL_BUDGET_MILLISECONDS == 0
		|| gRPC_NOTIFY_BUDGET_MILLISECONDS == 0
		|| gRPC_NOTIFICATION_QUEUE_CAPACITY == 0
		|| TAURI_OUTBOUND_QUEUE_CAPACITY == 0
		|| TAURI_COALESCE_CAPACITY == 0
		|| TAURI_COALESCE_WINDOW_MILLISECONDS == 0
		|| TAURI_COALESCE_MAX_ITEMS == 0
		|| TAURI_COALESCE_MAX_BYTES == 0
	{
		return Err(String::from(
			"transport policy: every limit must be positive",
		));
	}

	Ok(())
}

/// Validate the projected channel wire list.
///
/// # Errors
///
/// Returns a refusal naming the first empty or repeated wire.
pub fn Validate_Wires(Wires: &[String]) -> Result<(), String> {
	let mut Seen: Vec<&str> = Vec::new();

	for Wire in Wires {
		if Wire.is_empty() {
			return Err(String::from(
				"transport policy: channel wire must be non-empty",
			));
		}

		if Seen.contains(&Wire.as_str()) {
			return Err(format!(
				"transport policy: channel wire {Wire} is repeated"
			));
		}

		Seen.push(Wire.as_str());
	}

	Ok(())
}

/// Indices of `Wires` sorted by exact wire string for binary-search lookup.
fn Sorted_Wire_Order(Wires: &[String]) -> Vec<usize> {
	let mut Order: Vec<usize> = (0..Wires.len()).collect();

	Order.sort_by(|Left, Right| Wires[*Left].cmp(&Wires[*Right]));

	Order
}

/// Intern one authored static string into the shared Rust projection pool.
fn Pool_Index(Pool: &mut Vec<&'static str>, Value: &'static str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}

/// Append one packed Rust numeric column, sixteen values per line.
fn Push_Rust_Column<T: std::fmt::Display>(
	Out: &mut String,

	Name: &str,

	Type: &str,

	Values: &[T],
) {
	Out.push_str("const ");

	Out.push_str(Name);

	Out.push_str(":&[");

	Out.push_str(Type);

	Out.push_str("] = &[\n");

	for Chunk in Values.chunks(16) {
		Out.push('\t');

		for (Position, Value) in Chunk.iter().enumerate() {
			if Position > 0 {
				Out.push_str(", ");
			}

			let _ = write!(Out, "{Value}");
		}

		Out.push_str(",\n");
	}

	Out.push_str("];\n\n");
}

/// Append one generated Rust enum with `All` and `As_Str`.
fn Push_Rust_Enum(Out: &mut String, Name: &str, Variants: &[(&str, &str)]) {
	Out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n");

	Out.push_str("pub enum ");

	Out.push_str(Name);

	Out.push_str(" {\n");

	for (Variant, _) in Variants {
		Out.push('\t');

		Out.push_str(Variant);

		Out.push_str(",\n\n");
	}

	Out.push_str("}\n\n");

	Out.push_str("impl ");

	Out.push_str(Name);

	Out.push_str(
		" {\n\t/// Every value in table order.\n\tpub const All:&'static [",
	);

	Out.push_str(Name);

	Out.push_str("] = &[\n");

	for (Variant, _) in Variants {
		Out.push_str("\t\t");

		Out.push_str(Name);

		Out.push_str("::");

		Out.push_str(Variant);

		Out.push_str(",\n\n");
	}

	Out.push_str("\t];\n\n\t/// Canonical spelling.\n\tpub const fn As_Str(self) -> &'static str {\n\t\tmatch self {\n");

	for (Variant, Text) in Variants {
		Out.push_str("\t\t\t");

		Out.push_str(Name);

		Out.push_str("::");

		Out.push_str(Variant);

		Out.push_str(" => \"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Text));

		Out.push_str("\",\n\n");
	}

	Out.push_str("\t\t}\n\t}\n}\n\n");
}

/// Append one generated TypeScript enum object and type alias.
fn Push_TypeScript_Enum(
	Out: &mut String,

	Name: &str,

	Variants: &[(&str, &str)],
) {
	Out.push_str("export const ");

	Out.push_str(Name);

	Out.push_str(" = {\n");

	for (Variant, Text) in Variants {
		Out.push('\t');

		Out.push_str(Variant);

		Out.push_str(": \"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Text));

		Out.push_str("\",\n\n");
	}

	Out.push_str("} as const;\n\n");

	Out.push_str("export type ");

	Out.push_str(Name);

	Out.push_str(" = (typeof ");

	Out.push_str(Name);

	Out.push_str(")[keyof typeof ");

	Out.push_str(Name);

	Out.push_str("];\n\n");
}

/// Render the generated Rust transport-policy projection.
pub fn Render_Rust(Wires: &[String]) -> String {
	let mut Out = String::new();

	Out.push_str("//! # TransportPolicy: generated transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy\n//!\n//! Projected from `Common::Transport::Policy` and `Common::IPC::Channel` by Common's build script;\n//! consume through `Common::Generated::TransportPolicy`. Do not edit by hand.\n//!\n//! ## Contract\n//!\n//! - `TRANSPORT_CARRIER_POLICIES` holds one row per carrier; `ResolveTransportCarrier` returns its row.\n//! - `ENVELOPE_FIELDS` holds one row per carrier field role; `ResolveField` returns it.\n//! - `COALESCING_POLICIES` holds the coalescable renderer channels; `ResolveCoalescing` returns a row.\n//! - `CHANNEL_POLICIES` holds one row per Common IPC channel wire; `ResolveChannel` returns it.\n//! - The limit constants are the single authored frame, queue, budget and timeout numbers.\n//!\n//! ## Limits\n//!\n//! - Declares policy only; carrier adapters own their I/O loops.\n\n");

	Out.push_str("/// Schema identifier stamped into the projection.\npub const Schema:&str = \"");

	Out.push_str(Schema);

	Out.push_str("\";\n\n/// Projection version.\npub const Version:&str = \"");

	Out.push_str(Version);

	Out.push_str("\";\n\n");

	Push_Rust_Enum(
		&mut Out,
		"TransportCarrier",
		&[
			("gRPC", TransportCarrier::gRPC.As_Str()),
			("WebSocket", TransportCarrier::WebSocket.As_Str()),
			("MessagePort", TransportCarrier::MessagePort.As_Str()),
			("TauriIPC", TransportCarrier::TauriIPC.As_Str()),
			("Stdio", TransportCarrier::Stdio.As_Str()),
			("IPC", TransportCarrier::IPC.As_Str()),
		],
	);

	Push_Rust_Enum(
		&mut Out,
		"Framing",
		&[
			("gRPCLengthPrefixed", Framing::gRPCLengthPrefixed.As_Str()),
			("LengthPrefixed", Framing::LengthPrefixed.As_Str()),
			("StructuredMessage", Framing::StructuredMessage.As_Str()),
		],
	);

	Push_Rust_Enum(
		&mut Out,
		"EnvelopeKind",
		&[
			("Vine", EnvelopeKind::Vine.As_Str()),
			("JSONRPC", EnvelopeKind::JSONRPC.As_Str()),
			("Tauri", EnvelopeKind::Tauri.As_Str()),
			("JSONMessage", EnvelopeKind::JSONMessage.As_Str()),
			("OpaqueBytes", EnvelopeKind::OpaqueBytes.As_Str()),
		],
	);

	Push_Rust_Enum(
		&mut Out,
		"Correlation",
		&[
			("RequestIdentifier", Correlation::RequestIdentifier.As_Str()),
			("CorrelationID", Correlation::CorrelationID.As_Str()),
			("NumericID", Correlation::NumericID.As_Str()),
			("MessageID", Correlation::MessageID.As_Str()),
			("None", Correlation::None.As_Str()),
		],
	);

	Push_Rust_Enum(
		&mut Out,
		"Cancellation",
		&[
			("gRPCCancel", Cancellation::gRPCCancel.As_Str()),
			("TauriCancelEnvelope", Cancellation::TauriCancelEnvelope.As_Str()),
			("None", Cancellation::None.As_Str()),
		],
	);

	Push_Rust_Enum(
		&mut Out,
		"ErrorShape",
		&[
			("RPCError", ErrorShape::RPCError.As_Str()),
			("JSONError", ErrorShape::JSONError.As_Str()),
			("StructuredError", ErrorShape::StructuredError.As_Str()),
			("OpaqueBytes", ErrorShape::OpaqueBytes.As_Str()),
		],
	);

	Push_Rust_Enum(
		&mut Out,
		"Backpressure",
		&[
			("Bounded", Backpressure::Bounded.As_Str()),
			("DropOldest", Backpressure::DropOldest.As_Str()),
			("None", Backpressure::None.As_Str()),
		],
	);

	Push_Rust_Enum(
		&mut Out,
		"Coalescing",
		&[
			("MergeByKey", Coalescing::MergeByKey.As_Str()),
			("Bounded", Coalescing::Bounded.As_Str()),
			("None", Coalescing::None.As_Str()),
		],
	);

	Push_Rust_Enum(
		&mut Out,
		"FieldRole",
		&[
			("Correlation", FieldRole::Correlation.As_Str()),
			("CancelCorrelation", FieldRole::CancelCorrelation.As_Str()),
			("Method", FieldRole::Method.As_Str()),
			("Parameters", FieldRole::Parameters.As_Str()),
			("Result", FieldRole::Result.As_Str()),
			("Error", FieldRole::Error.As_Str()),
			("Origin", FieldRole::Origin.As_Str()),
			("Kind", FieldRole::Kind.As_Str()),
			("Type", FieldRole::Type.As_Str()),
			("Reason", FieldRole::Reason.As_Str()),
			("Channel", FieldRole::Channel.As_Str()),
			("MessageType", FieldRole::MessageType.As_Str()),
			("MessageID", FieldRole::MessageID.As_Str()),
			("Timestamp", FieldRole::Timestamp.As_Str()),
			("Payload", FieldRole::Payload.As_Str()),
			("Metadata", FieldRole::Metadata.As_Str()),
			("RequestIdentifier", FieldRole::RequestIdentifier.As_Str()),
			("ChannelID", FieldRole::ChannelID.As_Str()),
			("Request", FieldRole::Request.As_Str()),
			("Response", FieldRole::Response.As_Str()),
			("Notification", FieldRole::Notification.As_Str()),
			("Cancel", FieldRole::Cancel.As_Str()),
			("Code", FieldRole::Code.As_Str()),
			("Message", FieldRole::Message.As_Str()),
			("Data", FieldRole::Data.As_Str()),
			("Parameter", FieldRole::Parameter.As_Str()),
			(
				"RequestIdentifierToCancel",
				FieldRole::RequestIdentifierToCancel.As_Str(),
			),
		],
	);

	Out.push_str("/// One carrier's policy row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct TransportCarrierPolicy {\n\t/// The carrier.\n\tpub TransportCarrier:TransportCarrier,\n\n\t/// How the carrier frames messages.\n\tpub Framing:Framing,\n\n\t/// Which envelope schema the carrier carries.\n\tpub Envelope:EnvelopeKind,\n\n\t/// How responses are correlated.\n\tpub Correlation:Correlation,\n\n\t/// How in-flight work is cancelled.\n\tpub Cancellation:Cancellation,\n\n\t/// What error payload the carrier returns.\n\tpub ErrorShape:ErrorShape,\n\n\t/// What a slow consumer sees.\n\tpub Backpressure:Backpressure,\n\n\t/// Backpressure capacity; zero only for `None`.\n\tpub Capacity:u32,\n\n\t/// How repeated notifications may be folded.\n\tpub Coalescing:Coalescing,\n}\n\n");

	let mut TransportCarrier_TransportCarrier: Vec<u16> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	let mut TransportCarrier_Framing: Vec<u16> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	let mut TransportCarrier_Envelope: Vec<u16> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	let mut TransportCarrier_Correlation: Vec<u16> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	let mut TransportCarrier_Cancellation: Vec<u16> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	let mut TransportCarrier_Error_Shape: Vec<u16> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	let mut TransportCarrier_Backpressure: Vec<u16> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	let mut TransportCarrier_Capacity: Vec<u32> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	let mut TransportCarrier_Coalescing: Vec<u16> =
		Vec::with_capacity(TRANSPORT_CARRIER_POLICIES.len());

	for Row in TRANSPORT_CARRIER_POLICIES {
		TransportCarrier_TransportCarrier.push(Row.TransportCarrier as u16);

		TransportCarrier_Framing.push(Row.Framing as u16);

		TransportCarrier_Envelope.push(Row.Envelope as u16);

		TransportCarrier_Correlation.push(Row.Correlation as u16);

		TransportCarrier_Cancellation.push(Row.Cancellation as u16);

		TransportCarrier_Error_Shape.push(Row.ErrorShape as u16);

		TransportCarrier_Backpressure.push(Row.Backpressure as u16);

		TransportCarrier_Capacity.push(Row.Capacity);

		TransportCarrier_Coalescing.push(Row.Coalescing as u16);
	}

	Push_Rust_Column(
		&mut Out,
		"CARRIER_CARRIER",
		"u16",
		&TransportCarrier_TransportCarrier,
	);

	Push_Rust_Column(
		&mut Out,
		"CARRIER_FRAMING",
		"u16",
		&TransportCarrier_Framing,
	);

	Push_Rust_Column(
		&mut Out,
		"CARRIER_ENVELOPE",
		"u16",
		&TransportCarrier_Envelope,
	);

	Push_Rust_Column(
		&mut Out,
		"CARRIER_CORRELATION",
		"u16",
		&TransportCarrier_Correlation,
	);

	Push_Rust_Column(
		&mut Out,
		"CARRIER_CANCELLATION",
		"u16",
		&TransportCarrier_Cancellation,
	);

	Push_Rust_Column(
		&mut Out,
		"CARRIER_ERROR_SHAPE",
		"u16",
		&TransportCarrier_Error_Shape,
	);

	Push_Rust_Column(
		&mut Out,
		"CARRIER_BACKPRESSURE",
		"u16",
		&TransportCarrier_Backpressure,
	);

	Push_Rust_Column(
		&mut Out,
		"CARRIER_CAPACITY",
		"u32",
		&TransportCarrier_Capacity,
	);

	Push_Rust_Column(
		&mut Out,
		"CARRIER_COALESCING",
		"u16",
		&TransportCarrier_Coalescing,
	);

	Out.push_str(
		&"const fn Build_TransportCarriers() -> [TransportCarrierPolicy; COUNT] {\n\tlet mut Rows:[TransportCarrierPolicy; COUNT] = [TransportCarrierPolicy {\n\t\tTransportCarrier:TransportCarrier::gRPC,\n\t\tFraming:Framing::gRPCLengthPrefixed,\n\t\tEnvelope:EnvelopeKind::Vine,\n\t\tCorrelation:Correlation::RequestIdentifier,\n\t\tCancellation:Cancellation::gRPCCancel,\n\t\tErrorShape:ErrorShape::RPCError,\n\t\tBackpressure:Backpressure::Bounded,\n\t\tCapacity:0,\n\t\tCoalescing:Coalescing::None,\n\t}; COUNT];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < COUNT {\n\t\tRows[Index] = TransportCarrierPolicy {\n\t\t\tTransportCarrier:TransportCarrier::All[CARRIER_CARRIER[Index] as usize],\n\t\t\tFraming:Framing::All[CARRIER_FRAMING[Index] as usize],\n\t\t\tEnvelope:EnvelopeKind::All[CARRIER_ENVELOPE[Index] as usize],\n\t\t\tCorrelation:Correlation::All[CARRIER_CORRELATION[Index] as usize],\n\t\t\tCancellation:Cancellation::All[CARRIER_CANCELLATION[Index] as usize],\n\t\t\tErrorShape:ErrorShape::All[CARRIER_ERROR_SHAPE[Index] as usize],\n\t\t\tBackpressure:Backpressure::All[CARRIER_BACKPRESSURE[Index] as usize],\n\t\t\tCapacity:CARRIER_CAPACITY[Index],\n\t\t\tCoalescing:Coalescing::All[CARRIER_COALESCING[Index] as usize],\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n"
			.replace("COUNT", &TRANSPORT_CARRIER_POLICIES.len().to_string()),
	);

	Out.push_str("/// Every carrier policy row in `TransportCarrier::All` order.\npub const TRANSPORT_CARRIER_POLICIES:&[TransportCarrierPolicy] = &Build_TransportCarriers();\n\n/// Resolve one carrier's policy row.\npub fn ResolveTransportCarrier(Value:TransportCarrier) -> &'static TransportCarrierPolicy {\n\t&TRANSPORT_CARRIER_POLICIES[Value as usize]\n}\n\n");

	Out.push_str("/// One envelope field row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct EnvelopeField {\n\t/// The carrier whose envelope declares the field.\n\tpub TransportCarrier:TransportCarrier,\n\n\t/// The semantic role of the field.\n\tpub Role:FieldRole,\n\n\t/// The wire field name.\n\tpub Field:&'static str,\n\n\t/// The wire value type.\n\tpub Type:&'static str,\n\n\t/// Whether the field may be absent.\n\tpub Optional:bool,\n}\n\n");

	let mut Pool: Vec<&'static str> = Vec::new();

	let mut Envelope_TransportCarrier: Vec<u16> =
		Vec::with_capacity(ENVELOPE_FIELDS.len());

	let mut Envelope_Role: Vec<u16> = Vec::with_capacity(ENVELOPE_FIELDS.len());

	let mut Envelope_Field: Vec<u16> =
		Vec::with_capacity(ENVELOPE_FIELDS.len());

	let mut Envelope_Type: Vec<u16> = Vec::with_capacity(ENVELOPE_FIELDS.len());

	let mut Envelope_Optional: Vec<u16> =
		Vec::with_capacity(ENVELOPE_FIELDS.len());

	for Row in ENVELOPE_FIELDS {
		Envelope_TransportCarrier.push(Row.TransportCarrier as u16);

		Envelope_Role.push(Row.Role as u16);

		Envelope_Optional.push(if Row.Optional { 1 } else { 0 });
	}

	for Row in ENVELOPE_FIELDS {
		Envelope_Field.push(Pool_Index(&mut Pool, Row.Field));
	}

	for Row in ENVELOPE_FIELDS {
		Envelope_Type.push(Pool_Index(&mut Pool, Row.Type));
	}

	let mut Coalescing_Channel: Vec<u16> =
		Vec::with_capacity(COALESCING_POLICIES.len());

	let mut Coalescing_Mode: Vec<u16> =
		Vec::with_capacity(COALESCING_POLICIES.len());

	let mut Coalescing_Capacity: Vec<u32> =
		Vec::with_capacity(COALESCING_POLICIES.len());

	let mut Coalescing_Window: Vec<u32> =
		Vec::with_capacity(COALESCING_POLICIES.len());

	let mut Coalescing_Max_Items: Vec<u32> =
		Vec::with_capacity(COALESCING_POLICIES.len());

	let mut Coalescing_Max_Bytes: Vec<u32> =
		Vec::with_capacity(COALESCING_POLICIES.len());

	for Row in COALESCING_POLICIES {
		Coalescing_Channel.push(Pool_Index(&mut Pool, Row.Channel));

		Coalescing_Mode.push(Row.Mode as u16);

		Coalescing_Capacity.push(Row.Capacity);

		Coalescing_Window.push(Row.WindowMilliseconds);

		Coalescing_Max_Items.push(Row.MaxItems);

		Coalescing_Max_Bytes.push(Row.MaxBytes);
	}

	Out.push_str("/// Shared transport-policy string pool for envelope field/type and coalescing channel names.\nconst STRINGS:&[&'static str] = &[\n");

	for Value in &Pool {
		Out.push_str("\t\"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Value));

		Out.push_str("\",\n");
	}

	Out.push_str("];\n\nconst fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	Push_Rust_Column(
		&mut Out,
		"ENVELOPE_CARRIER",
		"u16",
		&Envelope_TransportCarrier,
	);

	Push_Rust_Column(&mut Out, "ENVELOPE_ROLE", "u16", &Envelope_Role);

	Push_Rust_Column(&mut Out, "ENVELOPE_FIELD", "u16", &Envelope_Field);

	Push_Rust_Column(&mut Out, "ENVELOPE_TYPE", "u16", &Envelope_Type);

	Push_Rust_Column(&mut Out, "ENVELOPE_OPTIONAL", "u16", &Envelope_Optional);

	Out.push_str(
		&"const fn Build_Envelope_Fields() -> [EnvelopeField; COUNT] {\n\tlet mut Rows:[EnvelopeField; COUNT] = [EnvelopeField {\n\t\tTransportCarrier:TransportCarrier::gRPC,\n\t\tRole:FieldRole::Correlation,\n\t\tField:\"\",\n\t\tType:\"\",\n\t\tOptional:false,\n\t}; COUNT];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < COUNT {\n\t\tRows[Index] = EnvelopeField {\n\t\t\tTransportCarrier:TransportCarrier::All[ENVELOPE_CARRIER[Index] as usize],\n\t\t\tRole:FieldRole::All[ENVELOPE_ROLE[Index] as usize],\n\t\t\tField:Text(STRINGS, ENVELOPE_FIELD, Index),\n\t\t\tType:Text(STRINGS, ENVELOPE_TYPE, Index),\n\t\t\tOptional:ENVELOPE_OPTIONAL[Index] != 0,\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n"
			.replace("COUNT", &ENVELOPE_FIELDS.len().to_string()),
	);

	Out.push_str("/// Every envelope field row in carrier then role order.\npub const ENVELOPE_FIELDS:&[EnvelopeField] = &Build_Envelope_Fields();\n\n");

	let mut Envelope_Order: Vec<u16> =
		(0..ENVELOPE_FIELDS.len() as u16).collect();

	Envelope_Order.sort_by_key(|Index| {
		(
			ENVELOPE_FIELDS[*Index as usize].TransportCarrier as usize,
			ENVELOPE_FIELDS[*Index as usize].Role as usize,
		)
	});

	Out.push_str("/// Envelope field indices sorted by carrier then role for binary-search lookup.\nconst ENVELOPE_ORDER:&[u16] = &[\n");

	for Index in &Envelope_Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n/// Resolve one envelope field row.\npub fn ResolveField(TransportCarrier:TransportCarrier, Role:FieldRole) -> Option<&'static EnvelopeField> {\n\tlet Key = (TransportCarrier as usize, Role as usize);\n\tlet mut Low = 0usize;\n\tlet mut High = ENVELOPE_ORDER.len();\n\twhile Low < High {\n\t\tlet Middle = (Low + High) / 2;\n\t\tlet Index = ENVELOPE_ORDER[Middle] as usize;\n\t\tlet Row = &ENVELOPE_FIELDS[Index];\n\t\tlet Current = (Row.TransportCarrier as usize, Row.Role as usize);\n\t\tif Current == Key {\n\t\t\treturn Some(Row);\n\t\t}\n\t\tif Current < Key {\n\t\t\tLow = Middle + 1;\n\t\t} else {\n\t\t\tHigh = Middle;\n\t\t}\n\t}\n\tNone\n}\n\n");

	Out.push_str("/// One coalescable channel policy row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct CoalescingPolicy {\n\t/// The renderer event channel.\n\tpub Channel:&'static str,\n\n\t/// The merge mode.\n\tpub Mode:Coalescing,\n\n\t/// Maximum pending envelopes before the caller emits inline.\n\tpub Capacity:u32,\n\n\t/// Maximum delay from the first buffered event to its flush.\n\tpub WindowMilliseconds:u32,\n\n\t/// Maximum envelopes folded into one flush pass.\n\tpub MaxItems:u32,\n\n\t/// Maximum estimated payload bytes folded into one flush pass.\n\tpub MaxBytes:u32,\n}\n\n");

	Push_Rust_Column(
		&mut Out,
		"COALESCING_CHANNEL",
		"u16",
		&Coalescing_Channel,
	);

	Push_Rust_Column(&mut Out, "COALESCING_MODE", "u16", &Coalescing_Mode);

	Push_Rust_Column(
		&mut Out,
		"COALESCING_CAPACITY",
		"u32",
		&Coalescing_Capacity,
	);

	Push_Rust_Column(
		&mut Out,
		"COALESCING_WINDOW_MILLISECONDS",
		"u32",
		&Coalescing_Window,
	);

	Push_Rust_Column(
		&mut Out,
		"COALESCING_MAX_ITEMS",
		"u32",
		&Coalescing_Max_Items,
	);

	Push_Rust_Column(
		&mut Out,
		"COALESCING_MAX_BYTES",
		"u32",
		&Coalescing_Max_Bytes,
	);

	Out.push_str(
		&"const fn Build_Coalescing() -> [CoalescingPolicy; COUNT] {\n\tlet mut Rows:[CoalescingPolicy; COUNT] = [CoalescingPolicy {\n\t\tChannel:\"\",\n\t\tMode:Coalescing::MergeByKey,\n\t\tCapacity:0,\n\t\tWindowMilliseconds:0,\n\t\tMaxItems:0,\n\t\tMaxBytes:0,\n\t}; COUNT];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < COUNT {\n\t\tRows[Index] = CoalescingPolicy {\n\t\t\tChannel:Text(STRINGS, COALESCING_CHANNEL, Index),\n\t\t\tMode:Coalescing::All[COALESCING_MODE[Index] as usize],\n\t\t\tCapacity:COALESCING_CAPACITY[Index],\n\t\t\tWindowMilliseconds:COALESCING_WINDOW_MILLISECONDS[Index],\n\t\t\tMaxItems:COALESCING_MAX_ITEMS[Index],\n\t\t\tMaxBytes:COALESCING_MAX_BYTES[Index],\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n"
			.replace("COUNT", &COALESCING_POLICIES.len().to_string()),
	);

	Out.push_str("/// Every coalescable renderer channel row.\npub const COALESCING_POLICIES:&[CoalescingPolicy] = &Build_Coalescing();\n\n");

	let mut Coalescing_Order: Vec<u16> =
		(0..COALESCING_POLICIES.len() as u16).collect();

	Coalescing_Order.sort_by(|Left, Right| {
		COALESCING_POLICIES[*Left as usize]
			.Channel
			.cmp(COALESCING_POLICIES[*Right as usize].Channel)
	});

	Out.push_str("/// Coalescing policy indices sorted by channel for binary-search lookup.\nconst COALESCING_ORDER:&[u16] = &[\n");

	for Index in &Coalescing_Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n/// Resolve one coalescable channel policy row.\npub fn ResolveCoalescing(Channel:&str) -> Option<&'static CoalescingPolicy> {\n\tlet mut Low = 0usize;\n\tlet mut High = COALESCING_ORDER.len();\n\twhile Low < High {\n\t\tlet Middle = (Low + High) / 2;\n\t\tlet Index = COALESCING_ORDER[Middle] as usize;\n\t\tlet Row = &COALESCING_POLICIES[Index];\n\t\tlet Current = Row.Channel;\n\t\tif Current == Channel {\n\t\t\treturn Some(Row);\n\t\t}\n\t\tif Current < Channel {\n\t\t\tLow = Middle + 1;\n\t\t} else {\n\t\t\tHigh = Middle;\n\t\t}\n\t}\n\tNone\n}\n\n");

	Out.push_str("/// One Common IPC channel's policy row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ChannelPolicy {\n\t/// The channel wire string.\n\tpub Wire:&'static str,\n\n\t/// The carrier.\n\tpub TransportCarrier:TransportCarrier,\n\n\t/// What a slow consumer sees.\n\tpub Backpressure:Backpressure,\n\n\t/// Backpressure capacity in frames or messages.\n\tpub Capacity:u32,\n\n\t/// How repeated notifications may be folded.\n\tpub Coalescing:Coalescing,\n}\n\n");

	Out.push_str("/// Every Common IPC channel wire in registry order.\nconst CHANNEL_WIRES:&[&str] = &[\n");

	for Wire in Wires {
		Out.push_str("\t\"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Wire));

		Out.push_str("\",\n");
	}

	Out.push_str("];\n\n");

	let Order = Sorted_Wire_Order(Wires);

	Out.push_str("/// Wire indices sorted by exact wire string for binary-search lookup.\nconst CHANNEL_ORDER:&[u16] = &[\n");

	for Index in &Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n");

	let _ = write!(
		Out,
		"const fn Build_Channels() -> [ChannelPolicy; {}] {{\n\tlet mut Rows:[ChannelPolicy; {}] = [ChannelPolicy {{\n\t\tWire:\"\",\n\t\tTransportCarrier:TransportCarrier::TauriIPC,\n\t\tBackpressure:Backpressure::DropOldest,\n\t\tCapacity:1024,\n\t\tCoalescing:Coalescing::None,\n\t}}; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tRows[Index] = ChannelPolicy {{\n\t\t\tWire:CHANNEL_WIRES[Index],\n\t\t\tTransportCarrier:TransportCarrier::TauriIPC,\n\t\t\tBackpressure:Backpressure::DropOldest,\n\t\t\tCapacity:1024,\n\t\t\tCoalescing:Coalescing::None,\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n",
		Wires.len(),
		Wires.len(),
		Wires.len(),
		Wires.len()
	);

	Out.push_str("/// Every Common IPC channel's policy row in registry order.\npub const CHANNEL_POLICIES:&[ChannelPolicy] = &Build_Channels();\n\n/// Resolve one channel policy row by its wire string.\npub fn ResolveChannel(Wire:&str) -> Option<&'static ChannelPolicy> {\n\tlet mut Low = 0usize;\n\tlet mut High = CHANNEL_ORDER.len();\n\twhile Low < High {\n\t\tlet Middle = (Low + High) / 2;\n\t\tlet Index = CHANNEL_ORDER[Middle] as usize;\n\t\tlet Current = CHANNEL_WIRES[Index];\n\t\tif Current == Wire {\n\t\t\treturn Some(&CHANNEL_POLICIES[Index]);\n\t\t}\n\t\tif Current < Wire {\n\t\t\tLow = Middle + 1;\n\t\t} else {\n\t\t\tHigh = Middle;\n\t\t}\n\t}\n\tNone\n}\n\n");

	Out.push_str("/// gRPC frame header size in bytes (flag plus length).\npub const gRPC_FRAME_HEADER_BYTES:usize = 5;\n\n");

	Out.push_str("/// gRPC frame length offset in bytes.\npub const gRPC_FRAME_LENGTH_OFFSET:usize = 1;\n\n");

	Out.push_str("/// gRPC frame length width in bytes.\npub const gRPC_FRAME_LENGTH_BYTES:usize = 4;\n\n");

	Out.push_str("/// gRPC uncompressed message frame flag.\npub const gRPC_FRAME_FLAG_MESSAGE:u8 = 0;\n\n");

	Out.push_str("/// gRPC-Web trailer frame flag.\npub const gRPC_FRAME_FLAG_TRAILERS:u8 = 0x80;\n\n");

	Out.push_str("/// Connect end-stream frame flag.\npub const gRPC_FRAME_FLAG_END_STREAM:u8 = 2;\n\n");

	Out.push_str("/// Length-prefixed framing header size in bytes.\npub const LENGTH_PREFIX_HEADER_BYTES:usize = 4;\n\n");

	Out.push_str("/// gRPC outbound sink capacity per multiplexer.\npub const gRPC_SINK_CAPACITY:usize = 1024;\n\n");

	Out.push_str("/// gRPC concurrent connection ceiling.\npub const gRPC_MAX_CONNECTIONS:usize = 100;\n\n");

	Out.push_str("/// gRPC concurrent pending request ceiling.\npub const gRPC_MAX_PENDING_REQUESTS:usize = 4096;\n\n");

	Out.push_str("/// gRPC concurrent reverse-RPC task ceiling.\npub const gRPC_MAX_REVERSE_TASKS:usize = 64;\n\n");

	Out.push_str("/// Largest encoded gRPC message in bytes (4 MiB).\npub const gRPC_MAX_MESSAGE_BYTES:usize = 4 * 1024 * 1024;\n\n");

	Out.push_str("/// Default gRPC request timeout in milliseconds.\npub const gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS:u64 = 5_000;\n\n");

	Out.push_str("/// Total gRPC connect budget in milliseconds.\npub const gRPC_CONNECT_BUDGET_MILLISECONDS:u64 = 30_000;\n\n");

	Out.push_str("/// gRPC accepted-connection slot wait in milliseconds.\npub const gRPC_CONNECTION_TIMEOUT_MILLISECONDS:u64 = 30_000;\n\n");

	Out.push_str("/// How long a gRPC cancellation frame may wait for queue capacity.\npub const gRPC_CANCEL_BUDGET_MILLISECONDS:u64 = 1_000;\n\n");

	Out.push_str("/// How long a gRPC notification may wait for queue capacity.\npub const gRPC_NOTIFY_BUDGET_MILLISECONDS:u64 = 5_000;\n\n");

	Out.push_str("/// Bounded gRPC notification coalescer queue capacity.\npub const gRPC_NOTIFICATION_QUEUE_CAPACITY:usize = 1024;\n\n");

	Out.push_str("/// Tauri IPC outbound queue capacity while the connection is down.\npub const TAURI_OUTBOUND_QUEUE_CAPACITY:usize = 1024;\n\n");

	Out.push_str("/// Tauri renderer coalescer pending envelope capacity.\npub const TAURI_COALESCE_CAPACITY:usize = 4096;\n\n");

	Out.push_str("/// Tauri renderer coalescer flush window in milliseconds.\npub const TAURI_COALESCE_WINDOW_MILLISECONDS:u64 = 8;\n\n");

	Out.push_str("/// Tauri renderer coalescer maximum envelopes per flush pass.\npub const TAURI_COALESCE_MAX_ITEMS:usize = 4096;\n\n");

	Out.push_str("/// Tauri renderer coalescer maximum estimated payload bytes per flush pass.\npub const TAURI_COALESCE_MAX_BYTES:usize = 8 * 1024 * 1024;\n\n");

	Out.push_str("/// Tauri invoke command carrying one request.\npub const TAURI_REQUEST_COMMAND:&str = \"MountainIPCInvoke\";\n\n");

	Out.push_str("/// Tauri invoke command carrying one received message or cancel envelope.\npub const TAURI_RECEIVE_COMMAND:&str = \"MountainIPCReceiveMessage\";\n\n");

	Out.push_str("/// Tauri command and event carrying one framed channel message.\npub const TAURI_CHANNEL_FRAME_COMMAND:&str = \"MountainChannelFrame\";\n\n");

	Out.push_str("/// Tombstone registry channel stamped on a Wind cancel envelope.\npub const TAURI_CANCEL_CHANNEL:&str = \"wind\";\n\n");

	Out.push_str("/// Cancel envelope kind.\npub const TAURI_CANCEL_KIND:&str = \"Cancel\";\n\n");

	Out.push_str(
		"/// Cancel envelope type.\npub const TAURI_CANCEL_TYPE:&str = \"cancel\";\n",
	);

	Out.push_str("/// Tauri request correlation field.\npub const TAURI_CORRELATION_FIELD:&str = \"correlationID\";\n\n");

	Out.push_str("/// Tauri request method field.\npub const TAURI_METHOD_FIELD:&str = \"method\";\n\n");

	Out.push_str("/// Tauri request parameters field.\npub const TAURI_PARAMETERS_FIELD:&str = \"params\";\n\n");

	Out.push_str("/// Tauri optional origin field.\npub const TAURI_ORIGIN_FIELD:&str = \"Origin\";\n\n");

	Out.push_str("/// Tauri cancel envelope channel field.\npub const TAURI_CANCEL_CHANNEL_FIELD:&str = \"channel\";\n\n");

	Out.push_str("/// Tauri cancel envelope kind field.\npub const TAURI_CANCEL_KIND_FIELD:&str = \"Kind\";\n\n");

	Out.push_str("/// Tauri cancel envelope type field.\npub const TAURI_CANCEL_TYPE_FIELD:&str = \"Type\";\n\n");

	Out.push_str("/// Tauri cancel envelope correlation field.\npub const TAURI_CANCEL_CORRELATION_FIELD:&str = \"CorrelationID\";\n\n");

	Out.push_str("/// Tauri cancel envelope reason field.\npub const TAURI_CANCEL_REASON_FIELD:&str = \"Reason\";\n\n");

	Out.push_str("/// WebSocket request correlation field.\npub const WEB_SOCKET_ID_FIELD:&str = \"id\";\n\n");

	Out.push_str("/// WebSocket request method field.\npub const WEB_SOCKET_METHOD_FIELD:&str = \"method\";\n\n");

	Out.push_str("/// WebSocket request parameters field.\npub const WEB_SOCKET_PARAMETERS_FIELD:&str = \"params\";\n\n");

	Out.push_str("/// WebSocket response result field.\npub const WEB_SOCKET_RESULT_FIELD:&str = \"result\";\n\n");

	Out.push_str("/// WebSocket response error field.\npub const WEB_SOCKET_ERROR_FIELD:&str = \"error\";\n");

	Out
}

/// Render the generated TypeScript carrier, envelope-field and coalescing
/// policy module.
///
/// This compact module carries the enums, the `TRANSPORT_CARRIER_POLICIES`,
/// `ENVELOPE_FIELDS` and `COALESCING_POLICIES` rows as positional column
/// tuples decoded into the exported row arrays, and their resolvers; the
/// main `TransportPolicy.ts` projection re-exports it, while
/// `CHANNEL_POLICIES` stays in the main projection because it is projected
/// from the Common IPC channel registry.
pub fn Render_TypeScript_Policy() -> String {
	let mut Out = String::new();

	Out.push_str("/**\n * # TransportPolicy/Policy: generated carrier, envelope-field and coalescing policy.\n *\n * Projected from `Common::Transport::Policy` by Common's build script; consume\n * through `@codeeditorland/common/Generated/TransportPolicy/Policy.js`.\n * Do not edit by hand. The main `TransportPolicy.ts` projection re-exports this\n * module so existing consumers keep one import path; `CHANNEL_POLICIES` and\n * `ResolveChannel` stay in the main projection because they are projected from\n * the Common IPC channel registry.\n *\n * ## Contract\n *\n * - `TRANSPORT_CARRIER_POLICIES` holds one row per carrier; `ResolveTransportCarrier` returns its row.\n * - `ENVELOPE_FIELDS` holds one row per carrier field role; `ResolveField` returns it.\n * - `COALESCING_POLICIES` holds the coalescable renderer channels; `ResolveCoalescing` returns a row.\n *\n * ## Limits\n *\n * - Declares policy only; carrier adapters own their I/O loops.\n */\n\n");

	Out.push_str("export const Schema = \"");

	Out.push_str(Schema);

	Out.push_str("\";\n\nexport const Version = \"");

	Out.push_str(Version);

	Out.push_str("\";\n\n");

	Push_TypeScript_Enum(
		&mut Out,
		"TransportCarrier",
		&[
			("gRPC", TransportCarrier::gRPC.As_Str()),
			("WebSocket", TransportCarrier::WebSocket.As_Str()),
			("MessagePort", TransportCarrier::MessagePort.As_Str()),
			("TauriIPC", TransportCarrier::TauriIPC.As_Str()),
			("Stdio", TransportCarrier::Stdio.As_Str()),
			("IPC", TransportCarrier::IPC.As_Str()),
		],
	);

	Push_TypeScript_Enum(
		&mut Out,
		"Framing",
		&[
			("gRPCLengthPrefixed", Framing::gRPCLengthPrefixed.As_Str()),
			("LengthPrefixed", Framing::LengthPrefixed.As_Str()),
			("StructuredMessage", Framing::StructuredMessage.As_Str()),
		],
	);

	Push_TypeScript_Enum(
		&mut Out,
		"EnvelopeKind",
		&[
			("Vine", EnvelopeKind::Vine.As_Str()),
			("JSONRPC", EnvelopeKind::JSONRPC.As_Str()),
			("Tauri", EnvelopeKind::Tauri.As_Str()),
			("JSONMessage", EnvelopeKind::JSONMessage.As_Str()),
			("OpaqueBytes", EnvelopeKind::OpaqueBytes.As_Str()),
		],
	);

	Push_TypeScript_Enum(
		&mut Out,
		"Correlation",
		&[
			("RequestIdentifier", Correlation::RequestIdentifier.As_Str()),
			("CorrelationID", Correlation::CorrelationID.As_Str()),
			("NumericID", Correlation::NumericID.As_Str()),
			("MessageID", Correlation::MessageID.As_Str()),
			("None", Correlation::None.As_Str()),
		],
	);

	Push_TypeScript_Enum(
		&mut Out,
		"Cancellation",
		&[
			("gRPCCancel", Cancellation::gRPCCancel.As_Str()),
			("TauriCancelEnvelope", Cancellation::TauriCancelEnvelope.As_Str()),
			("None", Cancellation::None.As_Str()),
		],
	);

	Push_TypeScript_Enum(
		&mut Out,
		"ErrorShape",
		&[
			("RPCError", ErrorShape::RPCError.As_Str()),
			("JSONError", ErrorShape::JSONError.As_Str()),
			("StructuredError", ErrorShape::StructuredError.As_Str()),
			("OpaqueBytes", ErrorShape::OpaqueBytes.As_Str()),
		],
	);

	Push_TypeScript_Enum(
		&mut Out,
		"Backpressure",
		&[
			("Bounded", Backpressure::Bounded.As_Str()),
			("DropOldest", Backpressure::DropOldest.As_Str()),
			("None", Backpressure::None.As_Str()),
		],
	);

	Push_TypeScript_Enum(
		&mut Out,
		"Coalescing",
		&[
			("MergeByKey", Coalescing::MergeByKey.As_Str()),
			("Bounded", Coalescing::Bounded.As_Str()),
			("None", Coalescing::None.As_Str()),
		],
	);

	Push_TypeScript_Enum(
		&mut Out,
		"FieldRole",
		&[
			("Correlation", FieldRole::Correlation.As_Str()),
			("CancelCorrelation", FieldRole::CancelCorrelation.As_Str()),
			("Method", FieldRole::Method.As_Str()),
			("Parameters", FieldRole::Parameters.As_Str()),
			("Result", FieldRole::Result.As_Str()),
			("Error", FieldRole::Error.As_Str()),
			("Origin", FieldRole::Origin.As_Str()),
			("Kind", FieldRole::Kind.As_Str()),
			("Type", FieldRole::Type.As_Str()),
			("Reason", FieldRole::Reason.As_Str()),
			("Channel", FieldRole::Channel.As_Str()),
			("MessageType", FieldRole::MessageType.As_Str()),
			("MessageID", FieldRole::MessageID.As_Str()),
			("Timestamp", FieldRole::Timestamp.As_Str()),
			("Payload", FieldRole::Payload.As_Str()),
			("Metadata", FieldRole::Metadata.As_Str()),
			("RequestIdentifier", FieldRole::RequestIdentifier.As_Str()),
			("ChannelID", FieldRole::ChannelID.As_Str()),
			("Request", FieldRole::Request.As_Str()),
			("Response", FieldRole::Response.As_Str()),
			("Notification", FieldRole::Notification.As_Str()),
			("Cancel", FieldRole::Cancel.As_Str()),
			("Code", FieldRole::Code.As_Str()),
			("Message", FieldRole::Message.As_Str()),
			("Data", FieldRole::Data.As_Str()),
			("Parameter", FieldRole::Parameter.As_Str()),
			(
				"RequestIdentifierToCancel",
				FieldRole::RequestIdentifierToCancel.As_Str(),
			),
		],
	);

	Out.push_str("export interface TransportCarrierPolicy {\n\treadonly TransportCarrier: TransportCarrier;\n\n\treadonly Framing: Framing;\n\n\treadonly Envelope: EnvelopeKind;\n\n\treadonly Correlation: Correlation;\n\n\treadonly Cancellation: Cancellation;\n\n\treadonly ErrorShape: ErrorShape;\n\n\treadonly Backpressure: Backpressure;\n\n\treadonly Capacity: number;\n\n\treadonly Coalescing: Coalescing;\n}\n\n");

	Out.push_str("const TransportCarrierPolicyColumns: readonly (readonly [TransportCarrier, Framing, EnvelopeKind, Correlation, Cancellation, ErrorShape, Backpressure, number, Coalescing])[] = [\n");

	for Row in TRANSPORT_CARRIER_POLICIES {
		let _ = write!(
			Out,
			"\t[\"{}\", \"{}\", \"{}\", \"{}\", \"{}\", \"{}\", \"{}\", {}, \"{}\"],\n",
			Hosted::Escape::Rust::Fn(Row.TransportCarrier.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Framing.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Envelope.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Correlation.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Cancellation.As_Str()),
			Hosted::Escape::Rust::Fn(Row.ErrorShape.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Backpressure.As_Str()),
			Row.Capacity,
			Hosted::Escape::Rust::Fn(Row.Coalescing.As_Str()),
		);
	}

	Out.push_str("];\n\nexport const TRANSPORT_CARRIER_POLICIES: readonly TransportCarrierPolicy[] = TransportCarrierPolicyColumns.map(([TransportCarrierValue, FramingValue, EnvelopeValue, CorrelationValue, CancellationValue, ErrorShapeValue, BackpressureValue, Capacity, CoalescingValue]) => ({ TransportCarrier: TransportCarrierValue, Framing: FramingValue, Envelope: EnvelopeValue, Correlation: CorrelationValue, Cancellation: CancellationValue, ErrorShape: ErrorShapeValue, Backpressure: BackpressureValue, Capacity, Coalescing: CoalescingValue }));\n\n");

	Out.push_str("export const ResolveTransportCarrier = (Value: TransportCarrier): TransportCarrierPolicy => TRANSPORT_CARRIER_POLICIES.find((Row) => Row.TransportCarrier === Value) ?? TRANSPORT_CARRIER_POLICIES[0]!;\n\n");

	Out.push_str("export interface EnvelopeField {\n\treadonly TransportCarrier: TransportCarrier;\n\n\treadonly Role: FieldRole;\n\n\treadonly Field: string;\n\n\treadonly Type: string;\n\n\treadonly Optional: boolean;\n}\n\n");

	Out.push_str("const EnvelopeFieldColumns: readonly (readonly [TransportCarrier, FieldRole, string, string, number])[] = [\n");

	for Row in ENVELOPE_FIELDS {
		let _ = write!(
			Out,
			"\t[\"{}\", \"{}\", \"{}\", \"{}\", {}],\n",
			Hosted::Escape::Rust::Fn(Row.TransportCarrier.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Role.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Field),
			Hosted::Escape::Rust::Fn(Row.Type),
			if Row.Optional { 1 } else { 0 },
		);
	}

	Out.push_str("];\n\nexport const ENVELOPE_FIELDS: readonly EnvelopeField[] = EnvelopeFieldColumns.map(([TransportCarrierValue, RoleValue, FieldValue, TypeValue, OptionalValue]) => ({ TransportCarrier: TransportCarrierValue, Role: RoleValue, Field: FieldValue, Type: TypeValue, Optional: OptionalValue === 1 }));\n\n");

	let mut Envelope_Order: Vec<usize> = (0..ENVELOPE_FIELDS.len()).collect();

	Envelope_Order.sort_by(|Left, Right| {
		(
			ENVELOPE_FIELDS[*Left].TransportCarrier.As_Str(),
			ENVELOPE_FIELDS[*Left].Role.As_Str(),
		)
			.cmp(&(
				ENVELOPE_FIELDS[*Right].TransportCarrier.As_Str(),
				ENVELOPE_FIELDS[*Right].Role.As_Str(),
			))
	});

	Out.push_str("const EnvelopeOrder: readonly number[] = [");

	for (Position, Index) in Envelope_Order.iter().enumerate() {
		if Position > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{Index}");
	}

	Out.push_str("];\n\nexport const ResolveField = (TransportCarrierValue: TransportCarrier, RoleValue: FieldRole): EnvelopeField | undefined => {\n\tlet Low = 0;\n\tlet High = EnvelopeOrder.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Row = ENVELOPE_FIELDS[EnvelopeOrder[Middle]!]!;\n\t\tif (Row.TransportCarrier === TransportCarrierValue && Row.Role === RoleValue) return Row;\n\t\tif (Row.TransportCarrier < TransportCarrierValue || (Row.TransportCarrier === TransportCarrierValue && Row.Role < RoleValue)) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n};\n\n");

	Out.push_str("export interface CoalescingPolicy {\n\treadonly Channel: string;\n\n\treadonly Mode: Coalescing;\n\n\treadonly Capacity: number;\n\n\treadonly WindowMilliseconds: number;\n\n\treadonly MaxItems: number;\n\n\treadonly MaxBytes: number;\n}\n\n");

	Out.push_str("const CoalescingPolicyColumns: readonly (readonly [string, Coalescing, number, number, number, number])[] = [\n");

	for Row in COALESCING_POLICIES {
		let _ = write!(
			Out,
			"\t[\"{}\", \"{}\", {}, {}, {}, {}],\n",
			Hosted::Escape::Rust::Fn(Row.Channel),
			Hosted::Escape::Rust::Fn(Row.Mode.As_Str()),
			Row.Capacity,
			Row.WindowMilliseconds,
			Row.MaxItems,
			Row.MaxBytes,
		);
	}

	Out.push_str("];\n\nexport const COALESCING_POLICIES: readonly CoalescingPolicy[] = CoalescingPolicyColumns.map(([Channel, ModeValue, Capacity, WindowMilliseconds, MaxItems, MaxBytes]) => ({ Channel, Mode: ModeValue, Capacity, WindowMilliseconds, MaxItems, MaxBytes }));\n\n");

	let mut Coalescing_Order: Vec<usize> =
		(0..COALESCING_POLICIES.len()).collect();

	Coalescing_Order.sort_by(|Left, Right| {
		COALESCING_POLICIES[*Left]
			.Channel
			.cmp(COALESCING_POLICIES[*Right].Channel)
	});

	Out.push_str("const CoalescingOrder: readonly number[] = [");

	for (Position, Index) in Coalescing_Order.iter().enumerate() {
		if Position > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{Index}");
	}

	Out.push_str("];\n\nexport const ResolveCoalescing = (Channel: string): CoalescingPolicy | undefined => {\n\tlet Low = 0;\n\tlet High = CoalescingOrder.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Row = COALESCING_POLICIES[CoalescingOrder[Middle]!]!;\n\t\tif (Row.Channel === Channel) return Row;\n\t\tif (Row.Channel < Channel) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n};\n\n");

	Out
}

/// Render the generated TypeScript transport-policy projection.
///
/// The carrier, envelope-field and coalescing policy rows live in the compact
/// `TransportPolicy/Policy.ts` module re-exported here; this projection owns
/// the channel policy rows projected from the Common IPC channel registry and
/// re-exports the scalar constants module for existing consumers.
pub fn Render_TypeScript(Wires: &[String]) -> String {
	let mut Out = String::new();

	Out.push_str("/**\n * # TransportPolicy: generated transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy\n *\n * Projected from `Common::Transport::Policy` and `Common::IPC::Channel` by Common's build script.\n * Consume through `@codeeditorland/common/Generated/TransportPolicy.js`. Do not edit by hand.\n *\n * ## Contract\n *\n * - The carrier, envelope-field and coalescing policy rows and resolvers live in `TransportPolicy/Policy.ts` and are re-exported here for existing consumers.\n * - `CHANNEL_POLICIES` holds one row per Common IPC channel wire; `ResolveChannel` returns it.\n * - The limit constants are the single authored frame, queue, budget and timeout numbers; they live in `TransportPolicy/Constants.ts` and are re-exported here for constant-only consumers.\n *\n * ## Limits\n *\n * - Declares policy only; carrier adapters own their I/O loops.\n */\n\n");

	Out.push_str("import {\n\tBackpressure,\n\tTransportCarrier,\n\tCoalescing,\n} from \"./TransportPolicy/Policy.js\";\n\nexport * from \"./TransportPolicy/Policy.js\";\n\n");

	Out.push_str("export interface ChannelPolicy {\n\treadonly Wire: string;\n\n\treadonly TransportCarrier: TransportCarrier;\n\n\treadonly Backpressure: Backpressure;\n\n\treadonly Capacity: number;\n\n\treadonly Coalescing: Coalescing;\n}\n\n");

	Out.push_str("const CHANNEL_WIRES: readonly string[] = [\n");

	for Wire in Wires {
		Out.push_str("\t\"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Wire));

		Out.push_str("\",\n");
	}

	Out.push_str("];\n\nconst CHANNEL_ORDER: readonly number[] = [\n");

	let Order = Sorted_Wire_Order(Wires);

	for Index in &Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\nexport const CHANNEL_POLICIES: readonly ChannelPolicy[] = CHANNEL_WIRES.map((Wire) => ({ Wire, TransportCarrier: TransportCarrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None }));\n\n");

	Out.push_str("export const ResolveChannel = (Wire: string): ChannelPolicy | undefined => {\n\tlet Low = 0;\n\tlet High = CHANNEL_ORDER.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Index = CHANNEL_ORDER[Middle]!;\n\t\tconst Current = CHANNEL_WIRES[Index]!;\n\t\tif (Current === Wire) return CHANNEL_POLICIES[Index];\n\t\tif (Current < Wire) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n};\n\n");

	Out.push_str("export * from \"./TransportPolicy/Constants.js\";\n");

	Out
}

/// Render the generated TypeScript transport-policy scalar constants module.
///
/// The frame, queue, budget, timeout and field constants are the only part of
/// the policy that constant-only consumers need; emitting them as a separate
/// generated module keeps those consumers off the policy tables. The main
/// TransportPolicy.ts projection re-exports this module so existing consumers
/// keep one import path.
pub fn Render_TypeScript_Constants() -> String {
	let mut Out = String::new();

	Out.push_str("/**\n * # TransportPolicy/Constants: generated transport framing, queue, budget, timeout and field constants.\n *\n * Projected from `Common::Transport::Policy` by Common's build script; consume\n * through `@codeeditorland/common/Generated/TransportPolicy/Constants.js`.\n * Do not edit by hand. The main `TransportPolicy.ts` projection re-exports this\n * module so existing consumers keep one import path.\n */\n\n");

	Out.push_str(
		r#"export const gRPC_FRAME_HEADER_BYTES = 5;

export const gRPC_FRAME_LENGTH_OFFSET = 1;

export const gRPC_FRAME_LENGTH_BYTES = 4;

export const gRPC_FRAME_FLAG_MESSAGE = 0;

export const gRPC_FRAME_FLAG_TRAILERS = 0x80;

export const gRPC_FRAME_FLAG_END_STREAM = 2;

export const LENGTH_PREFIX_HEADER_BYTES = 4;

export const gRPC_SINK_CAPACITY = 1024;

export const gRPC_MAX_CONNECTIONS = 100;

export const gRPC_MAX_PENDING_REQUESTS = 4096;

export const gRPC_MAX_REVERSE_TASKS = 64;

export const gRPC_MAX_MESSAGE_BYTES = 4 * 1024 * 1024;

export const gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS = 5_000;

export const gRPC_CONNECT_BUDGET_MILLISECONDS = 30_000;

export const gRPC_CONNECTION_TIMEOUT_MILLISECONDS = 30_000;

export const gRPC_CANCEL_BUDGET_MILLISECONDS = 1_000;

export const gRPC_NOTIFY_BUDGET_MILLISECONDS = 5_000;

export const gRPC_NOTIFICATION_QUEUE_CAPACITY = 1024;

export const TAURI_OUTBOUND_QUEUE_CAPACITY = 1024;

export const TAURI_COALESCE_CAPACITY = 4096;

export const TAURI_COALESCE_WINDOW_MILLISECONDS = 8;

export const TAURI_COALESCE_MAX_ITEMS = 4096;

export const TAURI_COALESCE_MAX_BYTES = 8 * 1024 * 1024;

export const TAURI_REQUEST_COMMAND = "MountainIPCInvoke";

export const TAURI_RECEIVE_COMMAND = "MountainIPCReceiveMessage";

export const TAURI_CHANNEL_FRAME_COMMAND = "MountainChannelFrame";

export const TAURI_CANCEL_CHANNEL = "wind";

export const TAURI_CANCEL_KIND = "Cancel";

export const TAURI_CANCEL_TYPE = "cancel";

export const TAURI_CORRELATION_FIELD = "correlationID";

export const TAURI_METHOD_FIELD = "method";

export const TAURI_PARAMETERS_FIELD = "params";

export const TAURI_ORIGIN_FIELD = "Origin";

export const TAURI_CANCEL_CHANNEL_FIELD = "channel";

export const TAURI_CANCEL_KIND_FIELD = "Kind";

export const TAURI_CANCEL_TYPE_FIELD = "Type";

export const TAURI_CANCEL_CORRELATION_FIELD = "CorrelationID";

export const TAURI_CANCEL_REASON_FIELD = "Reason";

export const WEB_SOCKET_ID_FIELD = "id";

export const WEB_SOCKET_METHOD_FIELD = "method";

export const WEB_SOCKET_PARAMETERS_FIELD = "params";

export const WEB_SOCKET_RESULT_FIELD = "result";

export const WEB_SOCKET_ERROR_FIELD = "error";"#,
	);

	Out
}

fn TransportCarrier_Identifier(
	TransportCarrier: TransportCarrier,
) -> &'static str {
	match TransportCarrier {
		TransportCarrier::gRPC => "gRPC",

		TransportCarrier::WebSocket => "WebSocket",

		TransportCarrier::MessagePort => "MessagePort",

		TransportCarrier::TauriIPC => "TauriIPC",

		TransportCarrier::Stdio => "Stdio",

		TransportCarrier::IPC => "IPC",
	}
}

fn Framing_Identifier(Framing: Framing) -> &'static str {
	match Framing {
		Framing::gRPCLengthPrefixed => "gRPCLengthPrefixed",

		Framing::LengthPrefixed => "LengthPrefixed",

		Framing::StructuredMessage => "StructuredMessage",
	}
}

fn Envelope_Identifier(Envelope: EnvelopeKind) -> &'static str {
	match Envelope {
		EnvelopeKind::Vine => "Vine",

		EnvelopeKind::JSONRPC => "JSONRPC",

		EnvelopeKind::Tauri => "Tauri",

		EnvelopeKind::JSONMessage => "JSONMessage",

		EnvelopeKind::OpaqueBytes => "OpaqueBytes",
	}
}

fn Correlation_Identifier(Correlation: Correlation) -> &'static str {
	match Correlation {
		Correlation::RequestIdentifier => "RequestIdentifier",

		Correlation::CorrelationID => "CorrelationID",

		Correlation::NumericID => "NumericID",

		Correlation::MessageID => "MessageID",

		Correlation::None => "None",
	}
}

fn Cancellation_Identifier(Cancellation: Cancellation) -> &'static str {
	match Cancellation {
		Cancellation::gRPCCancel => "gRPCCancel",

		Cancellation::TauriCancelEnvelope => "TauriCancelEnvelope",

		Cancellation::None => "None",
	}
}

fn ErrorShape_Identifier(ErrorShape: ErrorShape) -> &'static str {
	match ErrorShape {
		ErrorShape::RPCError => "RPCError",

		ErrorShape::JSONError => "JSONError",

		ErrorShape::StructuredError => "StructuredError",

		ErrorShape::OpaqueBytes => "OpaqueBytes",
	}
}

fn Backpressure_Identifier(Backpressure: Backpressure) -> &'static str {
	match Backpressure {
		Backpressure::Bounded => "Bounded",

		Backpressure::DropOldest => "DropOldest",

		Backpressure::None => "None",
	}
}

fn Coalescing_Identifier(Coalescing: Coalescing) -> &'static str {
	match Coalescing {
		Coalescing::MergeByKey => "MergeByKey",

		Coalescing::Bounded => "Bounded",

		Coalescing::None => "None",
	}
}

fn FieldRole_Identifier(Role: FieldRole) -> &'static str {
	match Role {
		FieldRole::Correlation => "Correlation",

		FieldRole::CancelCorrelation => "CancelCorrelation",

		FieldRole::Method => "Method",

		FieldRole::Parameters => "Parameters",

		FieldRole::Result => "Result",

		FieldRole::Error => "Error",

		FieldRole::Origin => "Origin",

		FieldRole::Kind => "Kind",

		FieldRole::Type => "Type",

		FieldRole::Reason => "Reason",

		FieldRole::Channel => "Channel",

		FieldRole::MessageType => "MessageType",

		FieldRole::MessageID => "MessageID",

		FieldRole::Timestamp => "Timestamp",

		FieldRole::Payload => "Payload",

		FieldRole::Metadata => "Metadata",

		FieldRole::RequestIdentifier => "RequestIdentifier",

		FieldRole::ChannelID => "ChannelID",

		FieldRole::Request => "Request",

		FieldRole::Response => "Response",

		FieldRole::Notification => "Notification",

		FieldRole::Cancel => "Cancel",

		FieldRole::Code => "Code",

		FieldRole::Message => "Message",

		FieldRole::Data => "Data",

		FieldRole::Parameter => "Parameter",

		FieldRole::RequestIdentifierToCancel => "RequestIdentifierToCancel",
	}
}

use std::fmt::Write as _;
