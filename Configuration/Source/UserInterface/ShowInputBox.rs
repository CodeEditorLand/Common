//! # ShowInputBox Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that shows an input box through
//! `UserInterfaceProvider`, resolving to the entered text or `None` when
//! cancelled.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Options` is forwarded as-is to `Provider.ShowInputBox`;
//!   the provider owns validation and errors.

use std::sync::Arc;

use super::{DTO::InputBox, Provider};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will display an input box to solicit
/// a string input from the user.
/// It uses the `UserInterfaceProvider` capability from the environment to
/// orchestrate the interaction with the frontend UI.
///
/// # Parameters
/// * `Options`: An `Option<InputBox::Struct>` containing settings for the input
///   box, such as a title, placeholder text, and initial value.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<String>`, containing the
/// text entered by the user, or `None` if the input box was cancelled.
pub fn Fn(
	Options:Option<InputBox::Struct>,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<String>> {
	Action::Struct::New(Arc::new(move |Provider:Arc<dyn Provider::Trait>| {
		let OptionsClone = Options.clone();

		Box::pin(async move { Provider.ShowInputBox(OptionsClone).await })
	}))
}
