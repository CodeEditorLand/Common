//! # Transport::Policy::Vocabulary::FieldRole: the semantic role of one envelope field

/// The semantic role of one envelope field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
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

/// Every field role in table order.
#[path = "FieldRole/All.rs"]
pub mod All;

/// Canonical field role spelling.
#[path = "FieldRole/As_Str.rs"]
pub mod As_Str;
