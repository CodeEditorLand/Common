//! # Transport::Policy::Vocabulary::FieldRole::As_Str: canonical field role spelling

impl super::Enum {
	/// Canonical field role spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::Correlation => "correlation",

			Self::CancelCorrelation => "cancelCorrelation",

			Self::Method => "method",

			Self::Parameters => "parameters",

			Self::Result => "result",

			Self::Error => "error",

			Self::Origin => "origin",

			Self::Kind => "kind",

			Self::Type => "type",

			Self::Reason => "reason",

			Self::Channel => "channel",

			Self::MessageType => "messageType",

			Self::MessageID => "messageID",

			Self::Timestamp => "timestamp",

			Self::Payload => "payload",

			Self::Metadata => "metadata",

			Self::RequestIdentifier => "requestIdentifier",

			Self::ChannelID => "channelID",

			Self::Request => "request",

			Self::Response => "response",

			Self::Notification => "notification",

			Self::Cancel => "cancel",

			Self::Code => "code",

			Self::Message => "message",

			Self::Data => "data",

			Self::Parameter => "parameter",

			Self::RequestIdentifierToCancel => "requestIdentifierToCancel",
		}
	}
}
