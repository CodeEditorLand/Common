// File: Common/Source/UserInterface/ShowOpenDialog.rs
// Role: Defines the `ShowOpenDialog` Action::Struct.
// Responsibilities:
//   - Provide a declarative effect for showing a native file or folder open
//     dialog.
//   - This effect abstracts the "what" (show an open dialog) from the "how"
//     (the UserInterfaceProvider implementation).

//! # ShowOpenDialog Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that opens a native file or folder dialog
//! through `UserInterfaceProvider`, resolving to the chosen paths or `None`
//! when cancelled.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Options` is forwarded as-is to
//!   `Provider::ShowOpenDialog`; the provider owns validation and errors.

use std::{path::PathBuf, sync::Arc};

use super::{DTO::OpenDialog, Provider};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will display a native dialog for
/// opening files or folders.
/// Uses the `UserInterfaceProvider` capability from the environment to
/// orchestrate the interaction with the frontend, which is responsible for
/// showing the actual OS-level dialog.
///
/// # Parameters
/// * `Options`: An `Option<OpenDialog::Struct>` containing settings for the
///   dialog, such as the title, whether to allow multiple selections, and if it
///   should select folders instead of files.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<Vec<PathBuf>>`, containing
/// the list of paths selected by the user, or `None` if the dialog was
/// cancelled.
pub fn Fn(
	Options:Option<OpenDialog::Struct>,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<Vec<PathBuf>>>
{
	Action::Struct::New(Arc::new(move |Provider:Arc<dyn Provider::Trait>| {
		let OptionsClone = Options.clone();

		Box::pin(async move { Provider.ShowOpenDialog(OptionsClone).await })
	}))
}
