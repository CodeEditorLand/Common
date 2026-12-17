//! # Output::Reveal: show a channel
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that opens and focuses an output channel's
//! view through `Output::Manager::Trait`, keeping focus where it is when
//! `PreserveFocus` is true.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Manager.Reveal` returns its own error through
//!   `Common::Enum` for an unknown channel.

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will reveal (open and focus) the
/// specified output channel in the user interface.
///
/// # Parameters
/// * `ChannelIdentifier`: The unique ID of the target channel.
/// * `PreserveFocus`: If `true`, the focus will remain in its current location
///   instead of moving to the output channel panel.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	ChannelIdentifier:String,

	PreserveFocus:bool,
) -> Action::Struct<Arc<dyn Manager::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Manager::Trait>| {
		let IdentifierClone = ChannelIdentifier.clone();

		Box::pin(async move {
			Capability.Reveal(IdentifierClone, PreserveFocus).await
		})
	}))
}
