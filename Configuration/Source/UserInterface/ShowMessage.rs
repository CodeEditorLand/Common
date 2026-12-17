// File: Common/Source/UserInterface/ShowMessage.rs
// Role: Defines the `ShowMessage` Action::Struct.
// Responsibilities:
//   - Provide a declarative effect for displaying a modal message to the user.
//   - This effect abstracts the "what" (show a message) from the "how" (the
//     UserInterfaceProvider implementation).

//! # ShowMessage Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that shows a message to the user with a
//! `Severity::Enum` and optional action buttons through the
//! `UserInterfaceProvider`, resolving to the clicked button title or `None`.
//!
//! ## What it refuses
//!
//! - Nothing locally: the `OptionsValue` is forwarded as-is to
//!   `Provider::ShowMessage`; a provider that rejects it returns its own
//!   error.

use std::sync::Arc;

use serde_json::Value;

use super::{DTO::Severity, Provider};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will display a message to the user
/// with a given severity and a set of optional action buttons.
/// It uses the `UserInterfaceProvider` capability from the environment to
/// perform the operation, which typically involves sending an event to the
/// frontend and waiting for the user's interaction.
///
/// # Parameters
/// * `Severity`: The `Severity::Enum` of the message (Info, Warning, Error).
/// * `Message`: The primary text content of the message.
/// * `OptionsValue`: A `serde_json::Value` representing the `Message::Struct`,
///   which can include a title, detail text, and a list of action buttons.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<String>`, containing the
/// string title of the action button the user clicked, or `None` if the
/// message was dismissed without an action.
pub fn Fn(
	Severity:Severity::Enum,

	Message:String,

	OptionsValue:Value,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<String>> {
	Action::Struct::New(Arc::new(move |Provider:Arc<dyn Provider::Trait>| {
		let MessageClone = Message.clone();

		let OptionsClone = OptionsValue.clone();

		Box::pin(async move {
			Provider
				.ShowMessage(Severity, MessageClone, Some(OptionsClone))
				.await
		})
	}))
}
