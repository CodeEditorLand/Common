//! # UserInterface::ShowMessage: show a message with action buttons
//!
//! ## Contract
//!
//! - `Fn(Severity, Message, OptionsValue) -> Action::EffectActionRow<Arc<dyn
//!   Provider::UserInterfaceProviderTrait>, Common::Enum, Option<String>>`:
//!   builds an effect that calls
//!   `Provider::UserInterfaceProviderTrait::ShowMessage` with
//!   `Some(OptionsValue)` and resolves to the clicked action button's title, or
//!   `None` when dismissed.
//! - `MUST` wrap `OptionsValue` in `Some` and pass it as the third argument,
//!   because the trait takes `Option<Value>` (mechanism: `Some(OptionsClone)`).
//! - `MUST` clone `Message` and `OptionsValue` on every execution so the effect
//!   can be applied more than once (mechanism: `.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not parse `OptionsValue`: it is an opaque `Value` forwarded as-is, so
//!   a provider that rejects it returns its own error.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that shows a message through
/// `Provider::UserInterfaceProviderTrait` and resolves to the clicked action
/// button's title, or `None` when dismissed.
///
/// # Parameters
/// * `Severity`: The `Severity::DTOSeverityEnum` of the message (Info, Warning,
///   Error).
/// * `Message`: The primary text content of the message.
/// * `OptionsValue`: A `serde_json::Value` representing the
///   `Message::DTOMessageRow`, which can include a title, detail text, and a
///   list of action buttons.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<String>`,
/// containing the string title of the action button the user clicked, or `None`
/// if the message was dismissed without an action.
pub fn Fn(
	Severity: Severity::DTOSeverityEnum,

	Message: String,

	OptionsValue: Value,
) -> Action::EffectActionRow<
	Arc<dyn Provider::UserInterfaceProviderTrait>,
	Common::ErrorCommon,
	Option<String>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Provider: Arc<dyn Provider::UserInterfaceProviderTrait>| {
			let MessageClone = Message.clone();

			let OptionsClone = OptionsValue.clone();

			Box::pin(async move {
				Provider
					.ShowMessage(Severity, MessageClone, Some(OptionsClone))
					.await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::{DTO::Severity, Provider};
use crate::{Effect::Action, Error::Common};
