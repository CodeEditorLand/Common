//! # Output::Dispose: remove a channel
//!
//! An `Action::Struct` that disposes of an output channel, removing the channel
//! and its content permanently.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Manager;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will dispose of the specified output
/// channel, removing it and its content permanently from the application.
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

		Box::pin(async move { Capability.Dispose(IdentifierClone).await })
	}))
}
