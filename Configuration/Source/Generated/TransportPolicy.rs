//! # TransportPolicy: generated transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy
//!
//! Projected from `Common::Transport::Policy` and `Common::IPC::Channel` by Common's build script;
//! consume through `Common::Generated::TransportPolicy`. Do not edit by hand.
//!
//! ## Contract
//!
//! - `CARRIER_POLICIES` holds one row per carrier; `ResolveCarrier` returns its row.
//! - `ENVELOPE_FIELDS` holds one row per carrier field role; `ResolveField` returns it.
//! - `COALESCING_POLICIES` holds the coalescable renderer channels; `ResolveCoalescing` returns a row.
//! - `CHANNEL_POLICIES` holds one row per Common IPC channel wire; `ResolveChannel` returns it.
//! - The limit constants are the single authored frame, queue, budget and timeout numbers.
//!
//! ## Limits
//!
//! - Declares policy only; carrier adapters own their I/O loops.

/// Schema identifier stamped into the projection.
pub const Schema:&str = "Land.TransportPolicy/1";

/// Projection version.
pub const Version:&str = "1.0.0";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Carrier {
	gRPC,

	WebSocket,

	MessagePort,

	TauriIPC,

	Stdio,

	IPC,

}

impl Carrier {
	/// Every value in table order.
	pub const All:&'static [Carrier] = &[
		Carrier::gRPC,

		Carrier::WebSocket,

		Carrier::MessagePort,

		Carrier::TauriIPC,

		Carrier::Stdio,

		Carrier::IPC,

	];

	/// Canonical spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Carrier::gRPC => "gRPC",

			Carrier::WebSocket => "WebSocket",

			Carrier::MessagePort => "MessagePort",

			Carrier::TauriIPC => "TauriIPC",

			Carrier::Stdio => "stdio",

			Carrier::IPC => "IPC",

		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Framing {
	GRPCLengthPrefixed,

	LengthPrefixed,

	StructuredMessage,

}

impl Framing {
	/// Every value in table order.
	pub const All:&'static [Framing] = &[
		Framing::GRPCLengthPrefixed,

		Framing::LengthPrefixed,

		Framing::StructuredMessage,

	];

	/// Canonical spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Framing::GRPCLengthPrefixed => "gRPCLengthPrefixed",

			Framing::LengthPrefixed => "lengthPrefixed",

			Framing::StructuredMessage => "structuredMessage",

		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnvelopeKind {
	Vine,

	JSONRPC,

	Tauri,

	JSONMessage,

	OpaqueBytes,

}

impl EnvelopeKind {
	/// Every value in table order.
	pub const All:&'static [EnvelopeKind] = &[
		EnvelopeKind::Vine,

		EnvelopeKind::JSONRPC,

		EnvelopeKind::Tauri,

		EnvelopeKind::JSONMessage,

		EnvelopeKind::OpaqueBytes,

	];

	/// Canonical spelling.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Correlation {
	RequestIdentifier,

	CorrelationID,

	NumericID,

	MessageID,

	None,

}

impl Correlation {
	/// Every value in table order.
	pub const All:&'static [Correlation] = &[
		Correlation::RequestIdentifier,

		Correlation::CorrelationID,

		Correlation::NumericID,

		Correlation::MessageID,

		Correlation::None,

	];

	/// Canonical spelling.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cancellation {
	GRPCCancel,

	TauriCancelEnvelope,

	None,

}

impl Cancellation {
	/// Every value in table order.
	pub const All:&'static [Cancellation] = &[
		Cancellation::GRPCCancel,

		Cancellation::TauriCancelEnvelope,

		Cancellation::None,

	];

	/// Canonical spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Cancellation::GRPCCancel => "gRPCCancel",

			Cancellation::TauriCancelEnvelope => "tauriCancelEnvelope",

			Cancellation::None => "none",

		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorShape {
	RPCError,

	JSONError,

	StructuredError,

	OpaqueBytes,

}

impl ErrorShape {
	/// Every value in table order.
	pub const All:&'static [ErrorShape] = &[
		ErrorShape::RPCError,

		ErrorShape::JSONError,

		ErrorShape::StructuredError,

		ErrorShape::OpaqueBytes,

	];

	/// Canonical spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			ErrorShape::RPCError => "rpcError",

			ErrorShape::JSONError => "JSONError",

			ErrorShape::StructuredError => "structuredError",

			ErrorShape::OpaqueBytes => "opaqueBytes",

		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Backpressure {
	Bounded,

	DropOldest,

	None,

}

impl Backpressure {
	/// Every value in table order.
	pub const All:&'static [Backpressure] = &[
		Backpressure::Bounded,

		Backpressure::DropOldest,

		Backpressure::None,

	];

	/// Canonical spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Backpressure::Bounded => "bounded",

			Backpressure::DropOldest => "dropOldest",

			Backpressure::None => "none",

		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coalescing {
	MergeByKey,

	Bounded,

	None,

}

impl Coalescing {
	/// Every value in table order.
	pub const All:&'static [Coalescing] = &[
		Coalescing::MergeByKey,

		Coalescing::Bounded,

		Coalescing::None,

	];

	/// Canonical spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Coalescing::MergeByKey => "mergeByKey",

			Coalescing::Bounded => "bounded",

			Coalescing::None => "none",

		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldRole {
	Correlation,

	CancelCorrelation,

	Method,

	Parameters,

	Result,

	Error,

	Origin,

	Kind,

	Type,

	Reason,

	Channel,

	MessageType,

	MessageID,

	Timestamp,

	Payload,

	Metadata,

	RequestIdentifier,

	ChannelID,

	Request,

	Response,

	Notification,

	Cancel,

	Code,

	Message,

	Data,

	Parameter,

	RequestIdentifierToCancel,

}

impl FieldRole {
	/// Every value in table order.
	pub const All:&'static [FieldRole] = &[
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

	/// Canonical spelling.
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
pub struct CarrierPolicy {
	/// The carrier.
	pub Carrier:Carrier,

	/// How the carrier frames messages.
	pub Framing:Framing,

	/// Which envelope schema the carrier carries.
	pub Envelope:EnvelopeKind,

	/// How responses are correlated.
	pub Correlation:Correlation,

	/// How in-flight work is cancelled.
	pub Cancellation:Cancellation,

	/// What error payload the carrier returns.
	pub ErrorShape:ErrorShape,

	/// What a slow consumer sees.
	pub Backpressure:Backpressure,

	/// Backpressure capacity; zero only for `None`.
	pub Capacity:u32,

	/// How repeated notifications may be folded.
	pub Coalescing:Coalescing,
}

/// Every carrier policy row in `Carrier::All` order.
pub const CARRIER_POLICIES:&[CarrierPolicy] = &[
	CarrierPolicy {
		Carrier:Carrier::gRPC,

		Framing:Framing::GRPCLengthPrefixed,

		Envelope:EnvelopeKind::Vine,

		Correlation:Correlation::RequestIdentifier,

		Cancellation:Cancellation::GRPCCancel,

		ErrorShape:ErrorShape::RPCError,

		Backpressure:Backpressure::Bounded,

		Capacity:1024,

		Coalescing:Coalescing::Bounded,
	},

	CarrierPolicy {
		Carrier:Carrier::WebSocket,

		Framing:Framing::StructuredMessage,

		Envelope:EnvelopeKind::JSONRPC,

		Correlation:Correlation::NumericID,

		Cancellation:Cancellation::None,

		ErrorShape:ErrorShape::JSONError,

		Backpressure:Backpressure::None,

		Capacity:0,

		Coalescing:Coalescing::None,
	},

	CarrierPolicy {
		Carrier:Carrier::MessagePort,

		Framing:Framing::StructuredMessage,

		Envelope:EnvelopeKind::OpaqueBytes,

		Correlation:Correlation::None,

		Cancellation:Cancellation::None,

		ErrorShape:ErrorShape::OpaqueBytes,

		Backpressure:Backpressure::None,

		Capacity:0,

		Coalescing:Coalescing::None,
	},

	CarrierPolicy {
		Carrier:Carrier::TauriIPC,

		Framing:Framing::StructuredMessage,

		Envelope:EnvelopeKind::Tauri,

		Correlation:Correlation::CorrelationID,

		Cancellation:Cancellation::TauriCancelEnvelope,

		ErrorShape:ErrorShape::StructuredError,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	CarrierPolicy {
		Carrier:Carrier::Stdio,

		Framing:Framing::LengthPrefixed,

		Envelope:EnvelopeKind::OpaqueBytes,

		Correlation:Correlation::None,

		Cancellation:Cancellation::None,

		ErrorShape:ErrorShape::OpaqueBytes,

		Backpressure:Backpressure::None,

		Capacity:0,

		Coalescing:Coalescing::None,
	},

	CarrierPolicy {
		Carrier:Carrier::IPC,

		Framing:Framing::LengthPrefixed,

		Envelope:EnvelopeKind::JSONMessage,

		Correlation:Correlation::MessageID,

		Cancellation:Cancellation::None,

		ErrorShape:ErrorShape::StructuredError,

		Backpressure:Backpressure::None,

		Capacity:0,

		Coalescing:Coalescing::None,
	},

];

/// Resolve one carrier's policy row.
pub fn ResolveCarrier(Value:Carrier) -> &'static CarrierPolicy {
	&CARRIER_POLICIES[Value as usize]
}

/// One envelope field row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvelopeField {
	/// The carrier whose envelope declares the field.
	pub Carrier:Carrier,

	/// The semantic role of the field.
	pub Role:FieldRole,

	/// The wire field name.
	pub Field:&'static str,

	/// The wire value type.
	pub Type:&'static str,

	/// Whether the field may be absent.
	pub Optional:bool,
}

/// Every envelope field row in carrier then role order.
pub const ENVELOPE_FIELDS:&[EnvelopeField] = &[
	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Request,

		Field:"request",

		Type:"bytes",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Response,

		Field:"response",

		Type:"bytes",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Notification,

		Field:"notification",

		Type:"bytes",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Cancel,

		Field:"cancel",

		Type:"bytes",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::ChannelID,

		Field:"channel_id",

		Type:"number",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::RequestIdentifier,

		Field:"request_identifier",

		Type:"number",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Method,

		Field:"method",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Parameter,

		Field:"parameter",

		Type:"bytes",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Result,

		Field:"result",

		Type:"bytes",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Error,

		Field:"error",

		Type:"message",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Code,

		Field:"code",

		Type:"number",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Message,

		Field:"message",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::Data,

		Field:"data",

		Type:"bytes",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::gRPC,

		Role:FieldRole::RequestIdentifierToCancel,

		Field:"request_identifier_to_cancel",

		Type:"number",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::WebSocket,

		Role:FieldRole::Correlation,

		Field:"id",

		Type:"number",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::WebSocket,

		Role:FieldRole::Method,

		Field:"method",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::WebSocket,

		Role:FieldRole::Parameters,

		Field:"params",

		Type:"array",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::WebSocket,

		Role:FieldRole::Result,

		Field:"result",

		Type:"any",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::WebSocket,

		Role:FieldRole::Error,

		Field:"error",

		Type:"string",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::Correlation,

		Field:"correlationID",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::Method,

		Field:"method",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::Parameters,

		Field:"params",

		Type:"array",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::Origin,

		Field:"Origin",

		Type:"string",

		Optional:true,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::Channel,

		Field:"channel",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::Kind,

		Field:"Kind",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::Type,

		Field:"Type",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::CancelCorrelation,

		Field:"CorrelationID",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::TauriIPC,

		Role:FieldRole::Reason,

		Field:"Reason",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::IPC,

		Role:FieldRole::MessageType,

		Field:"message_type",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::IPC,

		Role:FieldRole::MessageID,

		Field:"message_id",

		Type:"string",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::IPC,

		Role:FieldRole::Timestamp,

		Field:"timestamp",

		Type:"number",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::IPC,

		Role:FieldRole::Payload,

		Field:"payload",

		Type:"bytes",

		Optional:false,
	},

	EnvelopeField {
		Carrier:Carrier::IPC,

		Role:FieldRole::Metadata,

		Field:"metadata",

		Type:"object",

		Optional:true,
	},

];

/// Resolve one envelope field row.
pub fn ResolveField(Carrier:Carrier, Role:FieldRole) -> Option<&'static EnvelopeField> {
	ENVELOPE_FIELDS.iter().find(|Each| Each.Carrier == Carrier && Each.Role == Role)
}

/// One coalescable channel policy row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoalescingPolicy {
	/// The renderer event channel.
	pub Channel:&'static str,

	/// The merge mode.
	pub Mode:Coalescing,

	/// Maximum pending envelopes before the caller emits inline.
	pub Capacity:u32,

	/// Maximum delay from the first buffered event to its flush.
	pub WindowMilliseconds:u32,

	/// Maximum envelopes folded into one flush pass.
	pub MaxItems:u32,

	/// Maximum estimated payload bytes folded into one flush pass.
	pub MaxBytes:u32,
}

/// Every coalescable renderer channel row.
pub const COALESCING_POLICIES:&[CoalescingPolicy] = &[
	CoalescingPolicy {
		Channel:"sky://decorations/changed",

		Mode:Coalescing::MergeByKey,

		Capacity:4096,

		WindowMilliseconds:8,

		MaxItems:4096,

		MaxBytes:8388608,
	},

	CoalescingPolicy {
		Channel:"sky://diagnostics/changed",

		Mode:Coalescing::MergeByKey,

		Capacity:4096,

		WindowMilliseconds:8,

		MaxItems:4096,

		MaxBytes:8388608,
	},

];

/// Resolve one coalescable channel policy row.
pub fn ResolveCoalescing(Channel:&str) -> Option<&'static CoalescingPolicy> {
	COALESCING_POLICIES.iter().find(|Each| Each.Channel == Channel)
}

/// One Common IPC channel's policy row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelPolicy {
	/// The channel wire string.
	pub Wire:&'static str,

	/// The carrier.
	pub Carrier:Carrier,

	/// What a slow consumer sees.
	pub Backpressure:Backpressure,

	/// Backpressure capacity in frames or messages.
	pub Capacity:u32,

	/// How repeated notifications may be folded.
	pub Coalescing:Coalescing,
}

/// Every Common IPC channel's policy row in registry order.
pub const CHANNEL_POLICIES:&[ChannelPolicy] = &[
	ChannelPolicy {
		Wire:"cocoon:extensionActivated",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"cocoon:extensionHostMessage",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"cocoon:extensionHostReply",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"cocoon:notify",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"cocoon:request",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"commands:execute",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"commands:getAll",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"configuration:get",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"configuration:inspect",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"configuration:lookup",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"configuration:update",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"decorations:clear",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"decorations:get",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"decorations:getMany",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"decorations:set",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"diagnostic:log",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"encryption:decrypt",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"encryption:encrypt",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"environment:get",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionhostdebugservice:attachSession",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionhostdebugservice:close",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionhostdebugservice:reload",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionhostdebugservice:terminateSession",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionLock:acquire",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionLock:release",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"download:download",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:activate",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:download",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:get",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:getAll",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:getExtensions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:getExtensionsControlManifest",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:getInstalled",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:getCoreTranslation",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:getRecommendations",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:getUninstalled",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:getManifest",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:install",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:search",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:isActive",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:query",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:reinstall",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:resetPinnedStateForAllUserExtensions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:scanSystemExtensions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:scanUserExtensions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:uninstall",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:updateMetadata",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:zip",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extension:zIP",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:cloneFile",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:close",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:copy",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:delete",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:exists",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:mkdir",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:move",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:open",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:read",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:readBinary",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:readdir",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:readFile",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:realpath",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:rename",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:stat",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:unwatch",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:watch",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:write",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:writeBinary",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:writeFile",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"fileManagedSettings:getManagedSettings",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"fileManagedSettings:getRawManagedSettings",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:cancel",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:checkout",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:clone",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:exec",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:fetch",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:isAvailable",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:pull",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:push",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:revListCount",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"git:revParse",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"history:canGoBack",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"history:canGoForward",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"history:clear",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"history:getStack",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"history:goBack",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"history:goForward",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"history:push",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"keybinding:add",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"keybinding:evaluateWhen",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"keybinding:getAll",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"keybinding:lookup",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"keybinding:remove",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"keybinding:resolve",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"label:getBase",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"label:getUri",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"label:getWorkspace",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"lifecycle:advancePhase",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"lifecycle:getPhase",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"lifecycle:requestShutdown",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"lifecycle:setPhase",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"lifecycle:whenPhase",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"log:createLogger",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"log:registerLogger",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:createLogger",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:critical",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:debug",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:deregisterLogger",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:error",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:flush",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:getLevel",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:getRegisteredLoggers",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:info",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:log",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:registerLogger",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:setLevel",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:setVisibility",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:trace",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:warn",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"menubar:updateMenubar",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"model:close",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"model:get",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"model:getAll",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"model:open",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"model:revert",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"model:setEncoding",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"model:setReadonly",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"model:updateContent",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"native:openExternal",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"native:showItemInFolder",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:closeWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getEnvironmentPaths",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getWebSocketConfig",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeManagedSettings:getManagedSettings",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeManagedSettings:updatePolicyDefinitions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"notification:endProgress",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"notification:show",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"notification:showProgress",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"notification:updateProgress",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"output:append",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"output:appendLine",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"output:clear",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"output:create",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"output:dispose",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"output:replace",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"output:show",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:getMemoryInfo",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:destroyTunnel",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:setAddress",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:setTunnelInUse",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"progress:begin",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"progress:end",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"progress:report",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:findFiles",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:findInFiles",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:cancel",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:clearCache",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:close",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:delete",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:get",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:getItems",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:isUsed",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:keys",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:optimize",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:set",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:getValue",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:updateItems",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:onDidChangeItems",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"storage:logStorage",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"quickInput:showInputBox",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"quickInput:showQuickPick",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"textFile:read",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"textFile:write",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"textFile:save",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workingCopy:getAllDirty",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workingCopy:getDirtyCount",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workingCopy:isDirty",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workingCopy:setDirty",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"terminal:create",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"terminal:dispose",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"terminal:hide",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"terminal:sendText",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"terminal:show",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:setActive",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:setCwd",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:setInteracted",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:setShellIntegrationActive",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:shellExecutionEnd",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:shellExecutionStart",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"themes:getActive",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"themes:getColorTheme",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"themes:list",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"themes:set",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:applyUpdate",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:checkForUpdates",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:downloadUpdate",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:_getInitialState",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:isLatestVersion",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:quitAndInstall",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"url:registerExternalUriOpener",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workbench:getConfiguration",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:addFolder",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:addRecentlyOpened",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:clearRecentlyOpened",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:createUntitledWorkspace",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:deleteUntitledWorkspace",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:enterWorkspace",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:getDirtyWorkspaces",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:getFolders",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:getName",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:getRecentlyOpened",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:getWorkspaceIdentifier",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:removeFolder",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:removeRecentlyOpened",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:onDidChangeWorkspaceFolders",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:onDidChangeWorkspaceName",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:getWorkspace",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:getWorkspaceFolders",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:addWorkSpaceFolders",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:removeWorkSpaceFolders",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspace:find",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspace:findFiles",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"languages:getAll",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"languages:getLanguages",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"languages:getEncodedLanguageId",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideInlineCompletions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tree:getChildren",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tree:reveal",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tree:selectionChanged",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tree:collapseElement",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tree:expandElement",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tree:visibilityChanged",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tree:checkboxChanged",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tree:hasResolve",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"scm:createSourceControl",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"scm:getSourceControls",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"scm:setActiveProvider",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"debug:startDebugging",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"debug:stopDebugging",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"debug:getSessions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"debug:getBreakpoints",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"debug:addBreakpoints",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"debug:asDebugSourceUri",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"debug:removeBreakpoints",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tasks:executeTask",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tasks:getTasks",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"tasks:getTaskExecution",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"auth:getSessions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"auth:createSession",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"auth:removeSession",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"auth:validateToken",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mountain_get_status",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"UserInterface.ShowOpenDialog",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"UserInterface.ShowSaveDialog",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"dialog:showOpenDialog",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"dialog:showSaveDialog",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeDialog:parseDialogFilters",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeDialog:showOpenDialog",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"browserView:closeDevTools",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"browserView:getBrowserViews",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"browserView:openDevTools",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"browserView:updateConfiguration",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"browserView:updateWindowConfiguration",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"browserView:updateKeybindings",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"browserView:updateTheme",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"meteredConnection:SetIsBrowserConnectionMetered",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"commands:executeCommand",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"commands:getCommands",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"commands:onDidExecuteCommand",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"commands:onDidRegisterCommand",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"commands:registerCommand",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"commands:unregisterCommand",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"configuration:getValue",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"configuration:onDidChange",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"configuration:updateValue",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"diagnostic:bootMarksResponse",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"diagnostic:getBootMarks",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"editor:revealRange",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"env:asExternalUri",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"env:resolveExternalUri",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"file:renameFileAtomic",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:cancelRequest",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:getLanguages",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:prepareCallHierarchy",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:prepareDocumentPaste",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:prepareRename",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:prepareTypeHierarchy",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideCallHierarchyIncomingCalls",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideCallHierarchyOutgoingCalls",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideCodeActions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideCodeLenses",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideColorPresentations",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideCompletions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDeclaration",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDefinition",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentColors",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentFormattingEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentHighlights",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentLinks",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentOnDropEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentRangeFormattingEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentRangeSemanticTokens",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentRangesFormattingEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideDocumentSymbols",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideEvaluatableExpression",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideFoldingRanges",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideHover",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideImplementation",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideInlayHints",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideInlineValues",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideLinkedEditingRanges",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideMultiDocumentHighlights",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideNewSymbolNames",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideOnTypeFormattingEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:providePasteEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideReferences",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideRenameEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideSelectionRanges",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideSemanticTokens",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideSignatureHelp",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideStructuralDiff",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideTypeDefinition",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideTypeHierarchySubtypes",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideTypeHierarchySupertypes",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:provideWorkspaceSymbols",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:freeInlineCompletionsList",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:handleInlineCompletionDidShow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:handleInlineCompletionEndOfLifetime",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:handleInlineCompletionPartialAccept",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:handleInlineCompletionRejection",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:handleInlineCompletionSetCurrentModelId",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:handleInlineCompletionSetProviderOption",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseCallHierarchy",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseCodeActions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseCodeLenses",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseCompletionItems",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseDocumentLinks",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseDocumentOnDropEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseDocumentSemanticTokens",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseHover",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseInlayHints",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releasePasteEdits",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseSignatureHelp",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseTypeHierarchy",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:releaseWorkspaceSymbols",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:resolveCodeAction",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:resolveCodeLens",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:resolveCompletionItem",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:resolveDocumentLink",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:resolveDropEdit",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:resolveInlayHint",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:resolvePasteEdit",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"language:resolveWorkspaceSymbol",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"logger:setLogLevel",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:getArch",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:getCpuInfo",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:getExecPath",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:getPid",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:getPlatform",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:_applySpecificUpdate",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:setEarlyStagingDefault",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"update:setInternalOrg",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"window:getActiveWindowCount",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"window:getZoom",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"window:revealRange",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"window:setTitle",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"window:setZoom",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspace:openTextDocument",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"keyboardLayout:getKeyboardLayoutData",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"externalTerminal:getDefaultTerminalForPlatforms",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"sign:sign",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"sign:createNewMessage",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"sign:validate",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataProfiles:getProfiles",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"watcher:setVerboseLogging",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"urlHandler:registerHandler",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"urlHandler:open",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"urlHandler:create",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpManagement:getInstalled",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpManagement:install",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpManagement:uninstall",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpManagement:getGalleryServers",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpManagement:getLatest",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpWorkbenchManagement:getInstalled",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpWorkbenchManagement:getLocalServers",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpWorkbenchManagement:install",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpWorkbenchManagement:uninstall",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpGalleryManifest:getMcpGalleryManifest",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"mcpGalleryManifest:setMcpGalleryManifest",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"NativeMcpDiscoveryHelper:load",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"webview:setIgnoreMenuShortcuts",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"webview:setContextMenuVisible",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"webview:hideReference",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"webview:showReference",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"profileStorageListener:onDidChange",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"checksum:checksum",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"telemetryAppender:log",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"telemetryAppender:flush",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"customEndpointTelemetry:publicLog",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"customEndpointTelemetry:publicLogError",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"test:getResults",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"test:addResult",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"test:clearResults",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"browserViewGroup:getBrowserViews",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionGalleryManifest:setExtensionGalleryManifest",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"v8InspectProfiling:startProfiling",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"v8InspectProfiling:stopProfiling",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"diagnostics:getSystemInfo",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"diagnostics:getPerformanceInfo",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"diagnostics:getDiagnostics",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"diagnostics:getWorkspaceFileExtensions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"diagnostics:reportWorkspaceStats",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"languagePacks:getAvailableLanguages",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"languagePacks:getInstalledLanguages",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"languagePacks:getBuiltInExtensionTranslationsUri",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionTipsService:getImportantExecutableBasedTips",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionTipsService:getOtherExecutableBasedTips",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionTipsService:getAllWorkSpacesTips",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionTipsService:getConfigBasedTips",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionTipsService:getImportantExecutableBasedTipsForExecutable",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"languageDetection:detectLanguage",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"languageDetection:provideLanguageDetectionHints",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataSyncUtil:resolveDefaultIgnoredSettings",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataSyncUtil:resolveUserKeybindings",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataSyncUtil:resolveFormattingOptions",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"sharedWebContentExtractor:readImage",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataSync:_getInitialData",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataSyncAccount:getAccount",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataSyncStoreManagement:_getInitialData",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataAutoSync:triggerSync",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"userDataSyncMachines:getMachines",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"IUserDataSyncResourceProviderService:getRemoteSyncedProfiles",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"utilityProcessWorker:createWorker",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"utilityProcessWorker:disposeWorker",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:createTunnel",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"process:startTunnel",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"remoteTunnel:getTunnelStatus",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"remoteTunnel:getMode",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"playwright:__initialize",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"playwright:screenshot",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"policy:serialize",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"policy:registerPolicyChange",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"MountainIPCInvoke",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:setDisabled",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensions:setEnabled",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:fileSearch",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:onDidChangeResult",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:searchFile",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:searchText",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"search:textSearch",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"workspaces:getWorkSpaceName",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionHostStarter:createExtensionHost",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionHostStarter:getExitInfo",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionHostStarter:kill",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionHostStarter:start",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"extensionHostStarter:waitForExit",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:acceptDetachInstanceReply",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:acknowledgeDataEvent",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:attachToProcess",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:clearBuffer",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:createProcess",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:detachFromProcess",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:dispose",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:freePortKillProcess",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getBackendOS",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getCwd",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getDefaultSystemShell",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getEnvironment",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getInitialCwd",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getLatency",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getPerformanceMarks",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getProfiles",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getRevivedPtyNewId",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getTerminalLayoutInfo",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:getWslPath",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:input",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:installAutoReply",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:listProcesses",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:orphanQuestionReply",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:processBinary",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:reduceConnectionGraceTime",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:refreshProperty",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:requestDetachInstance",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:resize",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:reviveTerminalProcesses",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:sendSignal",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:serializeTerminalState",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:setNextCommandId",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:setParentWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:setTerminalLayoutInfo",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:setUnicodeVersion",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:shutdown",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:shutdownAll",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:spawn",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:start",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:uninstallAllAutoReplies",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:updateIcon",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:updateProperty",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:updateTitle",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"localPty:write",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:exit",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:findFreePort",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:focusWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getActiveWindowId",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getCurrentThermalState",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getCursorScreenPoint",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getOSColorScheme",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getOSProperties",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getOSStatistics",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getOSVirtualMachineHint",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getProcessId",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getSystemIdleState",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getSystemIdleTime",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getWindowCount",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:getWindows",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:hasClipboard",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:hasWSLFeatureInstalled",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:installShellCommand",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:isAdmin",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:isFullScreen",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:isMaximized",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:isOnBatteryPower",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:isPortFree",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:isPowerSaveBlockerStarted",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:isRunningUnderARM64Translation",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:isWindowAlwaysOnTop",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:killProcess",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:loadCertificates",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:lookupAuthorization",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:lookupKerberosAuthorization",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:maximizeWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:mergeAllWindowTabs",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:minimizeWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:moveItemToTrash",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:moveWindowTabToNewWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:moveWindowTop",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:newWindowTab",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:notifyReady",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:onDidChangeMaximizeState",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:openAgentsWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:openAuxiliaryWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:openDevTools",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:openDevToolsWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:openExternal",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:pickFileAndOpen",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:pickFileFolderAndOpen",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:pickFolderAndOpen",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:pickWorkspaceAndOpen",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:positionWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:quit",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:readClipboardBuffer",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:readClipboardFindText",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:readClipboardText",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:readImage",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:relaunch",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:reload",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:resolveProxy",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:saveWindowSplash",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:setBackgroundThrottling",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:setDocumentEdited",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:setMinimumSize",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:setRepresentedFilename",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:setTitle",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:setWindowAlwaysOnTop",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:showItemInFolder",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:showMessageBox",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:showNextWindowTab",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:showOpenDialog",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:showPreviousWindowTab",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:showSaveDialog",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:startPowerSaveBlocker",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:stopPowerSaveBlocker",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:toggleDevTools",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:toggleFullScreen",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:toggleWindowAlwaysOnTop",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:toggleWindowTabsBar",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:triggerPaste",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:uninstallShellCommand",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:unmaximizeWindow",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:updateTouchBar",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:updateWindowAccentColor",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:updateWindowControls",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:writeClipboardBuffer",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:writeClipboardFindText",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"nativeHost:writeClipboardText",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"terminal:layoutInfo",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"text:open",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

	ChannelPolicy {
		Wire:"url:openExternal",

		Carrier:Carrier::TauriIPC,

		Backpressure:Backpressure::DropOldest,

		Capacity:1024,

		Coalescing:Coalescing::None,
	},

];

/// Resolve one channel policy row by its wire string.
pub fn ResolveChannel(Wire:&str) -> Option<&'static ChannelPolicy> {
	CHANNEL_POLICIES.iter().find(|Each| Each.Wire == Wire)
}

/// gRPC frame header size in bytes (flag plus length).
pub const GRPC_FRAME_HEADER_BYTES:usize = 5;

/// gRPC frame length offset in bytes.
pub const GRPC_FRAME_LENGTH_OFFSET:usize = 1;

/// gRPC frame length width in bytes.
pub const GRPC_FRAME_LENGTH_BYTES:usize = 4;

/// gRPC uncompressed message frame flag.
pub const GRPC_FRAME_FLAG_MESSAGE:u8 = 0;

/// gRPC-Web trailer frame flag.
pub const GRPC_FRAME_FLAG_TRAILERS:u8 = 0x80;

/// Connect end-stream frame flag.
pub const GRPC_FRAME_FLAG_END_STREAM:u8 = 2;

/// Length-prefixed framing header size in bytes.
pub const LENGTH_PREFIX_HEADER_BYTES:usize = 4;

/// gRPC outbound sink capacity per multiplexer.
pub const GRPC_SINK_CAPACITY:usize = 1024;

/// gRPC concurrent connection ceiling.
pub const GRPC_MAX_CONNECTIONS:usize = 100;

/// gRPC concurrent pending request ceiling.
pub const GRPC_MAX_PENDING_REQUESTS:usize = 4096;

/// gRPC concurrent reverse-RPC task ceiling.
pub const GRPC_MAX_REVERSE_TASKS:usize = 64;

/// Largest encoded gRPC message in bytes (4 MiB).
pub const GRPC_MAX_MESSAGE_BYTES:usize = 4 * 1024 * 1024;

/// Default gRPC request timeout in milliseconds.
pub const GRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS:u64 = 5_000;

/// Total gRPC connect budget in milliseconds.
pub const GRPC_CONNECT_BUDGET_MILLISECONDS:u64 = 30_000;

/// gRPC accepted-connection slot wait in milliseconds.
pub const GRPC_CONNECTION_TIMEOUT_MILLISECONDS:u64 = 30_000;

/// How long a gRPC cancellation frame may wait for queue capacity.
pub const GRPC_CANCEL_BUDGET_MILLISECONDS:u64 = 1_000;

/// How long a gRPC notification may wait for queue capacity.
pub const GRPC_NOTIFY_BUDGET_MILLISECONDS:u64 = 5_000;

/// Bounded gRPC notification coalescer queue capacity.
pub const GRPC_NOTIFICATION_QUEUE_CAPACITY:usize = 1024;

/// Tauri IPC outbound queue capacity while the connection is down.
pub const TAURI_OUTBOUND_QUEUE_CAPACITY:usize = 1024;

/// Tauri renderer coalescer pending envelope capacity.
pub const TAURI_COALESCE_CAPACITY:usize = 4096;

/// Tauri renderer coalescer flush window in milliseconds.
pub const TAURI_COALESCE_WINDOW_MILLISECONDS:u64 = 8;

/// Tauri renderer coalescer maximum envelopes per flush pass.
pub const TAURI_COALESCE_MAX_ITEMS:usize = 4096;

/// Tauri renderer coalescer maximum estimated payload bytes per flush pass.
pub const TAURI_COALESCE_MAX_BYTES:usize = 8 * 1024 * 1024;

/// Tauri invoke command carrying one request.
pub const TAURI_REQUEST_COMMAND:&str = "MountainIPCInvoke";

/// Tauri invoke command carrying one received message or cancel envelope.
pub const TAURI_RECEIVE_COMMAND:&str = "MountainIPCReceiveMessage";

/// Tauri command and event carrying one framed channel message.
pub const TAURI_CHANNEL_FRAME_COMMAND:&str = "MountainChannelFrame";

/// Tombstone registry channel stamped on a Wind cancel envelope.
pub const TAURI_CANCEL_CHANNEL:&str = "wind";

/// Cancel envelope kind.
pub const TAURI_CANCEL_KIND:&str = "Cancel";

/// Cancel envelope type.
pub const TAURI_CANCEL_TYPE:&str = "cancel";
/// Tauri request correlation field.
pub const TAURI_CORRELATION_FIELD:&str = "correlationID";

/// Tauri request method field.
pub const TAURI_METHOD_FIELD:&str = "method";

/// Tauri request parameters field.
pub const TAURI_PARAMETERS_FIELD:&str = "params";

/// Tauri optional origin field.
pub const TAURI_ORIGIN_FIELD:&str = "Origin";

/// Tauri cancel envelope channel field.
pub const TAURI_CANCEL_CHANNEL_FIELD:&str = "channel";

/// Tauri cancel envelope kind field.
pub const TAURI_CANCEL_KIND_FIELD:&str = "Kind";

/// Tauri cancel envelope type field.
pub const TAURI_CANCEL_TYPE_FIELD:&str = "Type";

/// Tauri cancel envelope correlation field.
pub const TAURI_CANCEL_CORRELATION_FIELD:&str = "CorrelationID";

/// Tauri cancel envelope reason field.
pub const TAURI_CANCEL_REASON_FIELD:&str = "Reason";

/// WebSocket request correlation field.
pub const WEB_SOCKET_ID_FIELD:&str = "id";

/// WebSocket request method field.
pub const WEB_SOCKET_METHOD_FIELD:&str = "method";

/// WebSocket request parameters field.
pub const WEB_SOCKET_PARAMETERS_FIELD:&str = "params";

/// WebSocket response result field.
pub const WEB_SOCKET_RESULT_FIELD:&str = "result";

/// WebSocket response error field.
pub const WEB_SOCKET_ERROR_FIELD:&str = "error";
