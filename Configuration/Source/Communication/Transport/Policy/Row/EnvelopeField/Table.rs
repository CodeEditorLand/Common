//! # Transport::Policy::Row::EnvelopeField::Table: every envelope field row in carrier then role order

/// Every envelope field row in carrier then role order.
pub const Const: &[Struct] = &[
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Request,

		Field: "request",

		Type: "bytes",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Response,

		Field: "response",

		Type: "bytes",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Notification,

		Field: "notification",

		Type: "bytes",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Cancel,

		Field: "cancel",

		Type: "bytes",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::ChannelID,

		Field: "channel_id",

		Type: "number",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::RequestIdentifier,

		Field: "request_identifier",

		Type: "number",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Method,

		Field: "method",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Parameter,

		Field: "parameter",

		Type: "bytes",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Result,

		Field: "result",

		Type: "bytes",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Error,

		Field: "error",

		Type: "message",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Code,

		Field: "code",

		Type: "number",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Message,

		Field: "message",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::Data,

		Field: "data",

		Type: "bytes",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::gRPC,

		Role: FieldRole::Enum::RequestIdentifierToCancel,

		Field: "request_identifier_to_cancel",

		Type: "number",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::WebSocket,

		Role: FieldRole::Enum::Correlation,

		Field: "id",

		Type: "number",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::WebSocket,

		Role: FieldRole::Enum::Method,

		Field: "method",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::WebSocket,

		Role: FieldRole::Enum::Parameters,

		Field: "params",

		Type: "array",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::WebSocket,

		Role: FieldRole::Enum::Result,

		Field: "result",

		Type: "any",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::WebSocket,

		Role: FieldRole::Enum::Error,

		Field: "error",

		Type: "string",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::Correlation,

		Field: "correlationID",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::Method,

		Field: "method",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::Parameters,

		Field: "params",

		Type: "array",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::Origin,

		Field: "Origin",

		Type: "string",

		Optional: true,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::Channel,

		Field: "channel",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::Kind,

		Field: "Kind",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::Type,

		Field: "Type",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::CancelCorrelation,

		Field: "CorrelationID",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::TauriIPC,

		Role: FieldRole::Enum::Reason,

		Field: "Reason",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::IPC,

		Role: FieldRole::Enum::MessageType,

		Field: "message_type",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::IPC,

		Role: FieldRole::Enum::MessageID,

		Field: "message_id",

		Type: "string",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::IPC,

		Role: FieldRole::Enum::Timestamp,

		Field: "timestamp",

		Type: "number",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::IPC,

		Role: FieldRole::Enum::Payload,

		Field: "payload",

		Type: "bytes",

		Optional: false,
	},
	Struct {
		TransportCarrier: TransportCarrier::Enum::IPC,

		Role: FieldRole::Enum::Metadata,

		Field: "metadata",

		Type: "object",

		Optional: true,
	},
];

use super::Struct;

use super::super::super::Vocabulary::{FieldRole, TransportCarrier};
