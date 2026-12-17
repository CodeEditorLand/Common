//! # Output::Clear: empty a channel
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that clears an output channel's buffer through
//! the `Output::Manager::Trait`; the channel keeps its identity, only its
//! content is removed.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Manager.Clear` returns its own error through
//!   `Common::Enum` for an unknown channel.

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will clear the entire buffer of the
/// specified output channel.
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

		Box::pin(async move { Capability.Clear(IdentifierClone).await })
	}))
}
