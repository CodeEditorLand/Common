//! # UserInterface::ShowOpenDialog: open a native file or folder dialog
//!
//! ## Contract
//!
//! - `Fn(Options) -> Action::EffectActionRow<Arc<dyn
//!   Provider::UserInterfaceProviderTrait>, Common::Enum,
//!   Option<Vec<PathBuf>>>`: builds an effect that calls
//!   `Provider::UserInterfaceProviderTrait::ShowOpenDialog` with `Options` and
//!   resolves to the chosen paths, or `None` when cancelled.
//! - `MUST` clone `Options` on every execution so the effect can be applied
//!   more than once (mechanism: `Options.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not validate the options or select the paths:
//!   `UserInterface::Provider` owns validation and errors.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that opens a native file or folder dialog through
/// `Provider::UserInterfaceProviderTrait` and resolves to the chosen paths, or
/// `None` when cancelled.
///
/// # Parameters
/// * `Options`: An `Option<OpenDialog::DTOOpenDialog>` containing settings for
///   the dialog, such as the title, whether to allow multiple selections, and
///   if it should select folders instead of files.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<Vec<PathBuf>>`,
/// containing the list of paths selected by the user, or `None` if the dialog
/// was cancelled.
pub fn Fn(
	Options: Option<OpenDialog::DTOOpenDialog>,
) -> Action::EffectActionRow<
	Arc<dyn Provider::UserInterfaceProviderTrait>,
	Common::ErrorCommon,
	Option<Vec<PathBuf>>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Provider: Arc<dyn Provider::UserInterfaceProviderTrait>| {
			let OptionsClone = Options.clone();

			Box::pin(async move { Provider.ShowOpenDialog(OptionsClone).await })
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use super::{DTO::OpenDialog, Provider};
use crate::{Effect::Action, Error::Common};
