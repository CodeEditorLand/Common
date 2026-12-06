//! # ShowInputBox Effect
//!
//! Defines the `Action::Struct` for showing an input box to the user.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::{
	DTO::InputBox,
	UserInterfaceProvider::UserInterfaceProvider,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will display an input box to solicit
/// a string input from the user.
/// It uses the `UserInterfaceProvider` capability from the environment to
/// orchestrate the interaction with the frontend UI.
///
/// # Parameters
/// * `Options`: An `Option<InputBox::Struct>` containing settings for the
///   input box, such as a title, placeholder text, and initial value.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<String>`, containing the
/// text entered by the user, or `None` if the input box was cancelled.
pub fn Fn(
	Options:Option<InputBox::Struct>,
) -> Action::Struct<Arc<dyn UserInterfaceProvider>, Common::Enum, Option<String>> {
	Action::Struct::New(Arc::new(
		move |Provider:Arc<dyn UserInterfaceProvider>| {
			let OptionsClone = Options.clone();

			Box::pin(async move { Provider.ShowInputBox(OptionsClone).await })
		},
	))
}
