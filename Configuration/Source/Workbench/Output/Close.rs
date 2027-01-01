//! # Output::Close: hide a channel's view
//!
//! ## Contract
//!
//! - `Fn(ChannelIdentifier) -> Action::EffectActionRow<...>`: create an effect
//!   that closes the view of the channel named by `ChannelIdentifier` through
//!   `Manager::OutputManagerTrait`, resolving to `()`.
//! - `MUST NOT` dispose of the channel: only `Manager::Close` runs, so the
//!   buffer survives and can be revealed again.
//!
//! ## Limits
//!
//! - Nothing locally: `Manager.Close` returns its own error through
//!   `Common::Enum` for an unknown channel.

/// Creates an effect that, when executed, will close the view of the specified
/// output channel in the UI.
///
/// This does not dispose of the channel or its content; it can be revealed
/// again later.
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

			Box::pin(async move { Capability.Close(IdentifierClone).await })
		},
	))
}

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};
