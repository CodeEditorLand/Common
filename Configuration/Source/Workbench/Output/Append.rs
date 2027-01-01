//! # Output::Append: append text to a channel
//!
//! ## Contract
//!
//! - `Fn(ChannelIdentifier, Value) -> Action::EffectActionRow<...>`: create an
//!   effect that appends `Value` to the buffer of the channel named by
//!   `ChannelIdentifier` through `Manager::OutputManagerTrait`, resolving to
//!   `()`.
//! - `MUST NOT` hold or modify the buffer locally; the host owns the buffer and
//!   the effect only forwards to `Manager::Append`.
//!
//! ## Limits
//!
//! - Nothing locally: `Manager.Append` returns its own error through
//!   `Common::Enum` for an unknown channel.

/// Creates an effect that, when executed, will append a string to the
/// specified output channel's buffer.
///
/// # Parameters
/// * `ChannelIdentifier`: The unique ID of the target channel.
/// * `Value`: The string content to append.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success.
pub fn Fn(
	ChannelIdentifier: String,

	Value: String,
) -> Action::EffectActionRow<
	Arc<dyn Manager::OutputManagerTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Manager::OutputManagerTrait>| {
			let IdentifierClone = ChannelIdentifier.clone();

			let ValueClone = Value.clone();

			Box::pin(async move {
				Capability.Append(IdentifierClone, ValueClone).await
			})
		},
	))
}

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};
