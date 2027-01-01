//! # UserInterface::ShowQuickPick: show a quick pick list
//!
//! ## Contract
//!
//! - `Fn(Item, Options) -> Action::EffectActionRow<Arc<dyn
//!   Provider::UserInterfaceProviderTrait>, Common::Enum,
//!   Option<Vec<String>>>`: builds an effect that calls
//!   `Provider::UserInterfaceProviderTrait::ShowQuickPick` with `Item` and
//!   `Options` and resolves to the selected labels, or `None` when cancelled.
//! - `MUST` clone `Item` and `Options` on every execution so the effect can be
//!   applied more than once (mechanism: `.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not validate the items or the options: `UserInterface::Provider` owns
//!   validation and errors.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that shows a quick pick list through
/// `Provider::UserInterfaceProviderTrait` and resolves to the selected labels,
/// or `None` when cancelled.
///
/// # Parameters
/// * `Item`: A `Vec<QuickPickItem::DTOQuickPickItem>` representing the list of
///   items to display.
/// * `Options`: An `Option<QuickPick::DTOQuickPick>` containing settings for
///   the quick pick, such as the title and whether multiple selections are
///   allowed.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<Vec<String>>`,
/// containing the labels of the items selected by the user, or `None` if the
/// quick pick was cancelled.
pub fn Fn(
	Item: Vec<QuickPickItem::DTOQuickPickItem>,

	Options: Option<QuickPick::DTOQuickPick>,
) -> Action::EffectActionRow<
	Arc<dyn Provider::UserInterfaceProviderTrait>,
	Common::ErrorCommon,
	Option<Vec<String>>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Provider: Arc<dyn Provider::UserInterfaceProviderTrait>| {
			let ItemClone = Item.clone();

			let OptionsClone = Options.clone();

			Box::pin(async move {
				Provider.ShowQuickPick(ItemClone, OptionsClone).await
			})
		},
	))
}

use std::sync::Arc;

use super::{
	DTO::{QuickPick, QuickPickItem},
	Provider,
};
use crate::{Effect::Action, Error::Common};
