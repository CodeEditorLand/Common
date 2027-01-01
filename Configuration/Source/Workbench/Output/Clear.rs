//! # Output::Clear: empty a channel
//!
//! ## Contract
//!
//! - `Fn(ChannelIdentifier) -> Action::EffectActionRow<...>`: create an effect
//!   that clears the buffer of the channel named by `ChannelIdentifier` through
//!   `Manager::OutputManagerTrait`, resolving to `()`.
//! - `MUST` keep the channel's identity: only `Manager::Clear` runs, so the
//!   channel is emptied rather than removed.
//!
//! ## Limits
//!
//! - Nothing locally: `Manager.Clear` returns its own error through
//!   `Common::Enum` for an unknown channel.

/// Creates an effect that, when executed, will clear the entire buffer of the
/// specified output channel.
///
/// # Parameters
/// * `ChannelIdentifier`: The unique ID of the target channel.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success.
pub fn Fn(
	ChannelIdentifier: String,
) -> Action::EffectActionRow<
	Arc<dyn Manager::OutputManagerTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Manager::OutputManagerTrait>| {
			let IdentifierClone = ChannelIdentifier.clone();

			Box::pin(async move { Capability.Clear(IdentifierClone).await })
		},
	))
}

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};
