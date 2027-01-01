//! # StatusBar::Provider: the status-bar contract
//!
//! ## Contract
//!
//! - `SetStatusBarEntry(Entry: Struct) -> Result<(), Common::Enum>`: creates or
//!   updates the entry named by `Entry.EntryIdentifier`.
//! - `DisposeStatusBarEntry(EntryIdentifier) -> Result<(), Common::Enum>`:
//!   removes the entry from the UI.
//! - `SetStatusBarMessage(MessageIdentifier, Text) -> Result<(),
//!   Common::Enum>`: shows a temporary message.
//! - `DisposeStatusBarMessage(MessageIdentifier) -> Result<(), Common::Enum>`:
//!   removes the temporary message.
//! - `ProvideTooltip(EntryIdentifier) -> Result<Option<Value>, Common::Enum>`:
//!   reverse call that asks the extension host for a dynamic tooltip.
//! - `MUST` key entries by `EntryIdentifier` and messages by
//!   `MessageIdentifier` (mechanism: the identifier argument of each method).
//!
//! ## Limits
//!
//! - Does not name a concrete renderer: the contract names entries, not
//!   widgets.
//! - Does not allocate or rewrite `EntryIdentifier`: the DTO carries the
//!   spelling.
//! - The tooltip is an opaque optional `Value` (an `IMarkdownStringDTO`).

/// An abstract service contract for an environment component that can manage
/// the state and rendering of status bar entries and temporary messages.
///
/// Implemented by `MountainEnvironment` to define the operations that `Cocoon`
/// can request from the host to manage the UI state of the status bar.
#[async_trait]
pub trait StatusBarProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Informs the host to create a new status bar entry or update an existing
	/// one. The `EntryIdentifier` within the DTO identifies the entry.
	///
	/// # Parameters
	/// * `Entry`: The DTO containing the complete state of the status bar item.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot apply the entry.
	async fn SetStatusBarEntry(
		&self,

		Entry: StatusBarDTORow,
	) -> Result<(), Common::ErrorCommon>;

	/// Informs the host to dispose of (remove) a status bar entry from the UI.
	///
	/// # Parameters
	/// * `EntryIdentifier`: The unique identifier of the entry to remove.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot remove the entry.
	async fn DisposeStatusBarEntry(
		&self,

		EntryIdentifier: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Shows a temporary message in the status bar.
	///
	/// # Parameters
	/// * `MessageIdentifier`: A unique ID for this message instance.
	/// * `Text`: The text content of the message.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot show the message.
	async fn SetStatusBarMessage(
		&self,

		MessageIdentifier: String,

		Text: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Disposes of a temporary status bar message.
	///
	/// # Parameters
	/// * `MessageIdentifier`: The unique ID of the message to remove.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot remove the message.
	async fn DisposeStatusBarMessage(
		&self,

		MessageIdentifier: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Called *by* the host *to* the extension host (`Cocoon`) when a dynamic
	/// tooltip needs to be resolved for a status bar item.
	///
	/// # Parameters
	/// * `EntryIdentifier`: The unique identifier of the entry for which to
	///   provide a tooltip.
	///
	/// # Returns
	/// A `Result` containing an optional DTO for the tooltip (e.g.,
	/// `IMarkdownStringDTO`).
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the tooltip cannot be resolved.
	async fn ProvideTooltip(
		&self,

		EntryIdentifier: String,
	) -> Result<Option<Value>, Common::ErrorCommon>;
}

use async_trait::async_trait;
use serde_json::Value;

use super::DTO::StatusBarDTORow;
use crate::{Environment, Error::Common};
