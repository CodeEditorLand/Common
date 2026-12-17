//! # Output::Register: create a channel
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that registers a new output channel through
//! `Output::Manager::Trait`, resolving to its identifier; the host owns the
//! buffer from that point on.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Manager.RegisterChannel` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will register a new output channel
/// with the host application.
///
/// # Parameters
/// * `Name`: The human-readable name of the channel.
/// * `LanguageIdentifier`: An optional language ID for syntax highlighting.
///
/// # Returns
/// An `Action::Struct` that resolves with a unique `String` identifier for the
/// newly created channel.
pub fn Fn(
	Name:String,

	LanguageIdentifier:Option<String>,
) -> Action::Struct<Arc<dyn Manager::Trait>, Common::Enum, String> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Manager::Trait>| {
		let NameClone = Name.clone();

		let LanguageIdentifierClone = LanguageIdentifier.clone();

		Box::pin(async move {
			Capability.RegisterChannel(NameClone, LanguageIdentifierClone).await
		})
	}))
}
