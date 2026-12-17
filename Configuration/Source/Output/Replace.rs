//! # Output::Replace: overwrite a channel's buffer
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that replaces an output channel's entire
//! content with a new string through `Output::Manager::Trait`, rather than
//! appending.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Manager.Replace` returns its own error through
//!   `Common::Enum` for an unknown channel.

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will replace the entire buffer of
/// the specified output channel with a new string.
///
/// # Parameters
/// * `ChannelIdentifier`: The unique ID of the target channel.
/// * `Value`: The new string content for the channel.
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

		Box::pin(async move {
			Capability.Replace(IdentifierClone, ValueClone).await
		})
	}))
}
