//! # Output::Close: hide a channel's view
//!
//! ## Contract
//!
//! - `Fn(ChannelIdentifier) -> Action::Struct<...>`: create an effect that
//!   closes the view of the channel named by `ChannelIdentifier` through
//!   `Manager::Trait`, resolving to `()`.
//! - `MUST NOT` dispose of the channel: only `Manager::Close` runs, so the
//!   buffer survives and can be revealed again.
//!
//! ## Limits
//!
//! - Nothing locally: `Manager.Close` returns its own error through
//!   `Common::Enum` for an unknown channel.

use std::sync::Arc;

use super::Manager;

use crate::{Effect::Action, Error::Common};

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
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	ChannelIdentifier:String,
) -> Action::Struct<Arc<dyn Manager::Trait>, Common::Enum, ()> {

	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Manager::Trait>| {
		let IdentifierClone = ChannelIdentifier.clone();

		Box::pin(async move { Capability.Close(IdentifierClone).await })
	}))
}
