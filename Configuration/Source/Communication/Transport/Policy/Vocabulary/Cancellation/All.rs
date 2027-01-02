//! # Transport::Policy::Vocabulary::Cancellation::All: every cancellation strategy in table order

impl super::Enum {
	/// Every cancellation strategy in table order.
	pub const All: &'static [super::Enum] = &[
		super::Enum::gRPCCancel,
		super::Enum::TauriCancelEnvelope,
		super::Enum::None,
	];
}
