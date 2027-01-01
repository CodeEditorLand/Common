//! # UserInterface::Provider: the modal-interaction contract
//!
//! ## Contract
//!
//! - `ShowMessage(Severity, Message, Options) -> Result<Option<String>,
//!   Common::Enum>`: shows a message; resolves to the clicked action button's
//!   title, or `None` when dismissed.
//! - `ShowOpenDialog(Options) -> Result<Option<Vec<PathBuf>>, Common::Enum>`:
//!   opens a file or folder dialog; `None` when cancelled.
//! - `ShowSaveDialog(Options) -> Result<Option<PathBuf>, Common::Enum>`: opens
//!   a save dialog; `None` when cancelled.
//! - `ShowQuickPick(Item, Options) -> Result<Option<Vec<String>>,
//!   Common::Enum>`: shows a quick pick list; resolves to the selected labels,
//!   or `None` when cancelled.
//! - `ShowInputBox(Options) -> Result<Option<String>, Common::Enum>`: shows an
//!   input box; resolves to the entered text, or `None` when cancelled.
//! - `MUST` answer `Ok(None)` for a cancelled interaction and `Err` only for a
//!   provider failure (mechanism: `Result<Option<_>, Common::Enum>`).
//! - `MUST` accept `Options` as `None` on the dialog, quick pick and input box
//!   operations, leaving the defaults to the provider (mechanism:
//!   `Option<...>`).
//!
//! ## Limits
//!
//! - Does not render or validate any interaction: `MountainEnvironment`
//!   implements the trait and the answer comes from the `Sky` frontend.
//! - `ShowMessage` takes its options as an opaque `Value`, not
//!   `Message::DTOMessageRow` (mechanism: the parameter type).

/// The modal-interaction contract for an environment component: messages,
/// dialogs, quick pick lists and input boxes.
///
/// Implemented by `MountainEnvironment`; the methods are typically handled by
/// sending events to the `Sky` frontend and awaiting a response.
#[async_trait]
pub trait UserInterfaceProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Shows a message to the user with a given severity and optional action
	/// buttons.
	///
	/// # Returns
	/// A `Result` containing an `Option<String>` with the title of the clicked
	/// action button, or `None` if the message was dismissed.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot show the message.
	async fn ShowMessage(
		&self,

		Severity: Severity::DTOSeverityEnum,

		Message: String,

		Options: Option<Value>,
	) -> Result<Option<String>, Common::ErrorCommon>;

	/// Shows a dialog for opening files or folders.
	///
	/// # Returns
	/// A `Result` containing an `Option<Vec<PathBuf>>` with the selected
	/// paths, or `None` if the dialog was cancelled.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot show the dialog.
	async fn ShowOpenDialog(
		&self,

		Options: Option<OpenDialog::DTOOpenDialog>,
	) -> Result<Option<Vec<PathBuf>>, Common::ErrorCommon>;

	/// Shows a dialog for saving a file.
	///
	/// # Returns
	/// A `Result` containing the selected save path as an `Option<PathBuf>`, or
	/// `None` if the dialog was cancelled.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot show the dialog.
	async fn ShowSaveDialog(
		&self,

		Options: Option<SaveDialog::DTOSaveDialog>,
	) -> Result<Option<PathBuf>, Common::ErrorCommon>;

	/// Shows a quick pick list to the user.
	///
	/// # Returns
	/// A `Result` containing an `Option<Vec<String>>` with the labels of the
	/// selected items, or `None` if the quick pick was cancelled.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot show the list.
	async fn ShowQuickPick(
		&self,

		Item: Vec<QuickPickItem::DTOQuickPickItem>,

		Options: Option<QuickPick::DTOQuickPick>,
	) -> Result<Option<Vec<String>>, Common::ErrorCommon>;

	/// Shows an input box to solicit a string input from the user.
	///
	/// # Returns
	/// A `Result` containing the string entered by the user as an
	/// `Option<String>`, or `None` if the input box was cancelled.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot show the input box.
	async fn ShowInputBox(
		&self,

		Options: Option<InputBox::DTOInputBoxRowType>,
	) -> Result<Option<String>, Common::ErrorCommon>;
}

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
