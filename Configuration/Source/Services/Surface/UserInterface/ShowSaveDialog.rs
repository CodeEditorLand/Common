//! # UserInterface::ShowSaveDialog: open a native save dialog
//!
//! ## Contract
//!
//! - `Fn(Options) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum,
//!   Option<PathBuf>>`: builds an effect that calls
//!   `Provider::Trait::ShowSaveDialog` with `Options` and resolves to the
//!   chosen path, or `None` when cancelled.
//! - `MUST` clone `Options` on every execution so the effect can be applied
//!   more than once (mechanism: `Options.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not validate the options or write the file: `UserInterface::Provider`
//!   owns validation and errors.
//! - Does not execute the effect: the returned `Action::Struct` runs when the
//!   caller applies it with a provider.

/// Builds an effect that opens a native save dialog through `Provider::Trait`
/// and resolves to the chosen path, or `None` when cancelled.
///
/// # Parameters
/// * `Options`: An `Option<SaveDialog::Struct>` containing settings for the
///   dialog, such as the title and default path.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<PathBuf>`, containing the
/// path selected by the user for saving, or `None` if the dialog was
/// cancelled.
pub fn Fn(
	Options:Option<SaveDialog::DTOSaveDialog>,
) -> Action::EffectActionRow<Arc<dyn Provider::UserInterfaceProviderTrait>, Common::ErrorCommon, Option<PathBuf>> {
	Action::EffectActionRow::New(Arc::new(move |Provider:Arc<dyn Provider::UserInterfaceProviderTrait>| {
		let OptionsClone = Options.clone();

		Box::pin(async move { Provider.ShowSaveDialog(OptionsClone).await })
	}))
}

use std::{path::PathBuf, sync::Arc};

use super::{DTO::SaveDialog, Provider};
use crate::{Effect::Action, Error::Common};
