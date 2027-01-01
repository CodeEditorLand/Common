//! # Output::Register: create a channel
//!
//! ## Contract
//!
//! - `Fn(Name, LanguageIdentifier) -> Action::EffectActionRow<...>`: create an
//!   effect that registers a channel named `Name` through
//!   `Manager::OutputManagerTrait`, resolving to the identifier the host
//!   returns.
//! - `MUST NOT` allocate the identifier or the buffer locally: the host owns
//!   both and returns the `String` identifier (mechanism: `Result<String,
//!   Common::Enum>`).
//!
//! ## Limits
//!
//! - Nothing locally: `Manager.RegisterChannel` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will register a new output channel
/// with the host application.
///
/// # Parameters
/// * `Name`: The human-readable name of the channel.
/// * `LanguageIdentifier`: An optional language ID for syntax highlighting.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with a unique `String` identifier
/// for the newly created channel.
pub fn Fn(
	Name: String,

	LanguageIdentifier: Option<String>,
) -> Action::EffectActionRow<
	Arc<dyn Manager::OutputManagerTrait>,
	Common::ErrorCommon,
	String,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Manager::OutputManagerTrait>| {
			let NameClone = Name.clone();

			let LanguageIdentifierClone = LanguageIdentifier.clone();

			Box::pin(async move {
				Capability
					.RegisterChannel(NameClone, LanguageIdentifierClone)
					.await
			})
		},
	))
}

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};
