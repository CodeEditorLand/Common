//! # ShowSaveDialog Effect
//!
//! Defines the `Action::Struct` for showing a native file save dialog.
//!
//! Exports: `Fn`.

use std::{path::PathBuf, sync::Arc};

use super::{
	DTO::SaveDialog,
	UserInterfaceProvider::UserInterfaceProvider,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will display a native dialog for
/// saving a file.
/// Uses the `UserInterfaceProvider` capability from the environment to
/// orchestrate the interaction with the frontend.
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
	Options:Option<SaveDialog::Struct>,
) -> Action::Struct<Arc<dyn UserInterfaceProvider>, Common::Enum, Option<PathBuf>>
{
	Action::Struct::New(Arc::new(
		move |Provider:Arc<dyn UserInterfaceProvider>| {
			let OptionsClone = Options.clone();

			Box::pin(async move { Provider.ShowSaveDialog(OptionsClone).await })
		},
	))
}
