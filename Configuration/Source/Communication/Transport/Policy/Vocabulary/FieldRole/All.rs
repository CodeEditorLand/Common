//! # Transport::Policy::Vocabulary::FieldRole::All: every field role in table order

impl super::Enum {
	/// Every field role in table order.
	pub const All: &'static [super::Enum] = &[
		super::Enum::Correlation,
		super::Enum::CancelCorrelation,
		super::Enum::Method,
		super::Enum::Parameters,
		super::Enum::Result,
		super::Enum::Error,
		super::Enum::Origin,
		super::Enum::Kind,
		super::Enum::Type,
		super::Enum::Reason,
		super::Enum::Channel,
		super::Enum::MessageType,
		super::Enum::MessageID,
		super::Enum::Timestamp,
		super::Enum::Payload,
		super::Enum::Metadata,
		super::Enum::RequestIdentifier,
		super::Enum::ChannelID,
		super::Enum::Request,
		super::Enum::Response,
		super::Enum::Notification,
		super::Enum::Cancel,
		super::Enum::Code,
		super::Enum::Message,
		super::Enum::Data,
		super::Enum::Parameter,
		super::Enum::RequestIdentifierToCancel,
	];
}
