//! # UserInterface::ShowInputBox: request a string from the user
//!
//! ## Contract
//!
//! - `Fn(Options) -> Action::EffectActionRow<Arc<dyn
//!   Provider::UserInterfaceProviderTrait>, Common::Enum, Option<String>>`:
//!   builds an effect that calls
//!   `Provider::UserInterfaceProviderTrait::ShowInputBox` with `Options` and
//!   resolves to the entered text, or `None` when cancelled.
//! - `MUST` clone `Options` on every execution so the effect can be applied
//!   more than once (mechanism: `Options.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not validate the input: `UserInterface::Provider` owns validation and
//!   errors.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that shows an input box through
/// `Provider::UserInterfaceProviderTrait` and resolves to the entered text, or
/// `None` when cancelled.
///
/// # Parameters
/// * `Options`: An `Option<InputBox::DTOInputBoxRowType>` containing settings
///   for the input box, such as a title, placeholder text, and initial value.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<String>`,
/// containing the text entered by the user, or `None` if the input box was
/// cancelled.
pub fn Fn(
	Options: Option<InputBox::DTOInputBoxRowType>,
) -> Action::EffectActionRow<
	Arc<dyn Provider::UserInterfaceProviderTrait>,
	Common::ErrorCommon,
	Option<String>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Provider: Arc<dyn Provider::UserInterfaceProviderTrait>| {
			let OptionsClone = Options.clone();

			Box::pin(async move { Provider.ShowInputBox(OptionsClone).await })
		},
	))
}

use std::sync::Arc;

use super::{DTO::InputBox, Provider};
use crate::{Effect::Action, Error::Common};
