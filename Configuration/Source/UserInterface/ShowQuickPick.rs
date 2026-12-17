// File: Common/Source/UserInterface/ShowQuickPick.rs
// Role: Defines the `ShowQuickPick` Action::Struct.
// Responsibilities:
//   - Provide a declarative effect for showing a quick pick list to the user.
//   - This effect abstracts the "what" (show a quick pick) from the "how" (the
//     UserInterfaceProvider implementation).

//! # ShowQuickPick Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that shows a quick-pick list through
//! `UserInterfaceProvider`, resolving to the selected item labels or `None`
//! when cancelled.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Items` and `Options` are forwarded as-is to
//!   `Provider::ShowQuickPick`; the provider owns validation and errors.

use std::sync::Arc;

use super::{
	DTO::{QuickPick, QuickPickItem},
	Provider,
};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will display a quick pick list to
/// the user, allowing them to select one or more items.
/// It uses the `UserInterfaceProvider` capability from the environment to
/// orchestrate the interaction with the frontend UI.
///
/// # Parameters
/// * `Items`: A `Vec<QuickPickItem::Struct>` representing the list of items to
///   display.
/// * `Options`: An `Option<QuickPick::Struct>` containing settings for the
///   quick pick, such as the title and whether multiple selections are allowed.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<Vec<String>>`, containing
/// the labels of the items selected by the user, or `None` if the quick pick
/// was cancelled.
pub fn Fn(
	Items:Vec<QuickPickItem::Struct>,

	Options:Option<QuickPick::Struct>,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<Vec<String>>>
{
	Action::Struct::New(Arc::new(move |Provider:Arc<dyn Provider::Trait>| {
		let ItemsClone = Items.clone();

		let OptionsClone = Options.clone();

		Box::pin(async move {
			Provider.ShowQuickPick(ItemsClone, OptionsClone).await
		})
	}))
}
