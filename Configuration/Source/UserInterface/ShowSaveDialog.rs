//! # ShowSaveDialog Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that opens a native save dialog through
//! `UserInterfaceProvider`, resolving to the chosen path or `None` when
//! cancelled.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Options` is forwarded as-is to
//!   `Provider.ShowSaveDialog`; the provider owns validation and errors.

use std::{path::PathBuf, sync::Arc};

use super::{DTO::SaveDialog, Provider};
use crate::{Effect::Action, Error::Common};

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
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<PathBuf>> {
	Action::Struct::New(Arc::new(move |Provider:Arc<dyn Provider::Trait>| {
		let OptionsClone = Options.clone();

		Box::pin(async move { Provider.ShowSaveDialog(OptionsClone).await })
	}))
}
