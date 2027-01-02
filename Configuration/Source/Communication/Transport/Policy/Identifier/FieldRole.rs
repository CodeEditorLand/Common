//! # Transport::Policy::Identifier::FieldRole: the generated identifier spelling of FieldRole

/// The generated identifier spelling of one `FieldRole::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::Correlation => "Correlation",

		Enum::CancelCorrelation => "CancelCorrelation",

		Enum::Method => "Method",

		Enum::Parameters => "Parameters",

		Enum::Result => "Result",

		Enum::Error => "Error",

		Enum::Origin => "Origin",

		Enum::Kind => "Kind",

		Enum::Type => "Type",

		Enum::Reason => "Reason",

		Enum::Channel => "Channel",

		Enum::MessageType => "MessageType",

		Enum::MessageID => "MessageID",

		Enum::Timestamp => "Timestamp",

		Enum::Payload => "Payload",

		Enum::Metadata => "Metadata",

		Enum::RequestIdentifier => "RequestIdentifier",

		Enum::ChannelID => "ChannelID",

		Enum::Request => "Request",

		Enum::Response => "Response",

		Enum::Notification => "Notification",

		Enum::Cancel => "Cancel",

		Enum::Code => "Code",

		Enum::Message => "Message",

		Enum::Data => "Data",

		Enum::Parameter => "Parameter",

		Enum::RequestIdentifierToCancel => "RequestIdentifierToCancel",
	}
}

use super::super::Vocabulary::FieldRole::Enum;
