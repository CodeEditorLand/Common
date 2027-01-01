//! # Output::Dispose: remove a channel
//!
//! ## Contract
//!
//! - `Fn(ChannelIdentifier) -> Action::EffectActionRow<...>`: create an effect
//!   that disposes of the channel named by `ChannelIdentifier` through
//!   `Manager::OutputManagerTrait`, resolving to `()`.
//! - `MUST NOT` keep the channel or its content: only `Manager::Dispose` runs,
//!   which removes both.
//!
//! ## Limits
//!
//! - Nothing locally: `Manager.Dispose` returns its own error through
//!   `Common::Enum` for an unknown channel.

/// Creates an effect that, when executed, will dispose of the specified output
/// channel, removing it and its content permanently from the application.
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

			Box::pin(async move { Capability.Dispose(IdentifierClone).await })
		},
	))
}

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};
