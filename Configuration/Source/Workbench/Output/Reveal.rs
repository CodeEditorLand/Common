//! # Output::Reveal: show a channel
//!
//! ## Contract
//!
//! - `Fn(ChannelIdentifier, PreserveFocus) -> Action::EffectActionRow<...>`:
//!   create an effect that opens and focuses the view of the channel named by
//!   `ChannelIdentifier` through `Manager::OutputManagerTrait`, resolving to
//!   `()`.
//! - `MUST` forward `PreserveFocus` unchanged: `true` keeps the focus where it
//!   is (mechanism: the `bool` is passed through to `Manager::Reveal`).
//!
//! ## Limits
//!
//! - Nothing locally: `Manager.Reveal` returns its own error through
//!   `Common::Enum` for an unknown channel.

/// Creates an effect that, when executed, will reveal (open and focus) the
/// specified output channel in the user interface.
///
/// # Parameters
/// * `ChannelIdentifier`: The unique ID of the target channel.
/// * `PreserveFocus`: If `true`, the focus will remain in its current location
///   instead of moving to the output channel panel.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success.
pub fn Fn(
	ChannelIdentifier: String,

	PreserveFocus: bool,
) -> Action::EffectActionRow<
	Arc<dyn Manager::OutputManagerTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Manager::OutputManagerTrait>| {
			let IdentifierClone = ChannelIdentifier.clone();

			Box::pin(async move {
				Capability.Reveal(IdentifierClone, PreserveFocus).await
			})
		},
	))
}

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};
