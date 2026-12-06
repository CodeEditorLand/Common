//! # Output::Append: append text to a channel
//!
//! An `Action::Struct` that appends a string to an output channel's buffer. The
//! caller names the channel; the host owns the buffer.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Manager;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will append a string to the
/// specified output channel's buffer.
///
/// # Parameters
/// * `ChannelIdentifier`: The unique ID of the target channel.
/// * `Value`: The string content to append.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	ChannelIdentifier:String,

	Value:String,
) -> Action::Struct<Arc<dyn Manager::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Manager::Trait>| {
		let IdentifierClone = ChannelIdentifier.clone();

		let ValueClone = Value.clone();

		Box::pin(
			async move { Capability.Append(IdentifierClone, ValueClone).await },
		)
	}))
}
