//! # UserInterfaceProvider Trait
//!
//! ## What this is
//!
//! The abstract contract for modal UI interactions (`ShowMessage`,
//! `ShowOpenDialog`, `ShowSaveDialog`, `ShowQuickPick`, `ShowInputBox`),
//! implemented by `MountainEnvironment` and typically answered by the Sky
//! frontend.
//!
//! ## What it refuses
//!
//! - Every operation is fallible and resolves to `None` when cancelled;
//!   failures surface as `Common::Enum`.

use std::path::PathBuf;

use async_trait::async_trait;
use serde_json::Value;

use super::DTO::{
	InputBox,
	OpenDialog,
	QuickPick,
	QuickPickItem,
	SaveDialog,
	Severity,
};
use crate::{Environment, Error::Common};

/// An abstract service contract for an environment component that can perform
/// UI interactions that require user input, such as showing dialogs, messages,
/// and quick pick menus.
/// Implemented by `MountainEnvironment` so that the methods are
/// typically handled by sending events to the `Sky` frontend and awaiting a
/// response.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Shows a message to the user with a given severity and optional action
	/// buttons.
	///
	/// # Returns
	/// A `Result` containing an `Option<String>` with the title of the clicked
	/// action button, or `None` if the message was dismissed.
	async fn ShowMessage(
		&self,

		Severity:Severity::Enum,

		Message:String,

		Options:Option<Value>,
	) -> Result<Option<String>, Common::Enum>;

	/// Shows a dialog for opening files or folders.
	///
	/// # Returns
	/// A `Result` containing an `Option<Vec<PathBuf>>` with the selected
	/// paths, or `None` if the dialog was cancelled.
	async fn ShowOpenDialog(
		&self,

		Options:Option<OpenDialog::Struct>,
	) -> Result<Option<Vec<PathBuf>>, Common::Enum>;

	/// Shows a dialog for saving a file.
	///
	/// # Returns
	/// A `Result` containing the selected save path as an `Option<PathBuf>`, or
	/// `None` if the dialog was cancelled.
	async fn ShowSaveDialog(
		&self,

		Options:Option<SaveDialog::Struct>,
	) -> Result<Option<PathBuf>, Common::Enum>;

	/// Shows a quick pick list to the user.
	///
	/// # Returns
	/// A `Result` containing an `Option<Vec<String>>` with the labels of the
	/// selected items, or `None` if the quick pick was cancelled.
	async fn ShowQuickPick(
		&self,

		Items:Vec<QuickPickItem::Struct>,

		Options:Option<QuickPick::Struct>,
	) -> Result<Option<Vec<String>>, Common::Enum>;

	/// Shows an input box to solicit a string input from the user.
	///
	/// # Returns
	/// A `Result` containing the string entered by the user as an
	/// `Option<String>`, or `None` if the input box was cancelled.
	async fn ShowInputBox(
		&self,

		Options:Option<InputBox::Struct>,
	) -> Result<Option<String>, Common::Enum>;
}
