//! # StatusBar::Provider: the status-bar contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can manage
//! the state and rendering of status bar entries and temporary messages.
//!
//! ## Why it exists
//!
//! An extension contributes an item; the host renders it. One contract covers
//! create, update, dispose, temporary messages and the reverse call that
//! resolves a dynamic tooltip, so neither side learns the other's internals.
//!
//! ## What it refuses
//!
//! - A concrete renderer: the contract names entries, not widgets.
//! - A renamed identifier: `EntryIdentifier` is the spelling the DTO carries.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use super::DTO::Entry::Struct;
use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can manage
/// the state and rendering of status bar entries and temporary messages.
///
/// Implemented by `MountainEnvironment` to define the operations that `Cocoon`
/// can request from the host to manage the UI state of the status bar.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Informs the host to create a new status bar entry or update an existing
	/// one. The `EntryIdentifier` within the DTO identifies the entry.
	///
	/// # Parameters
	/// * `Entry`: The DTO containing the complete state of the status bar item.
	async fn SetStatusBarEntry(
		&self,

		Entry:Struct,
	) -> Result<(), Common::Enum>;

	/// Informs the host to dispose of (remove) a status bar entry from the UI.
	///
	/// # Parameters
	/// * `EntryIdentifier`: The unique identifier of the entry to remove.
	async fn DisposeStatusBarEntry(
		&self,

		EntryIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Shows a temporary message in the status bar.
	///
	/// # Parameters
	/// * `MessageIdentifier`: A unique ID for this message instance.
	/// * `Text`: The text content of the message.
	async fn SetStatusBarMessage(
		&self,

		MessageIdentifier:String,

		Text:String,
	) -> Result<(), Common::Enum>;

	/// Disposes of a temporary status bar message.
	///
	/// # Parameters
	/// * `MessageIdentifier`: The unique ID of the message to remove.
	async fn DisposeStatusBarMessage(
		&self,

		MessageIdentifier:String,
	) -> Result<(), Common::Enum>;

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
	async fn ProvideTooltip(
		&self,

		EntryIdentifier:String,
	) -> Result<Option<Value>, Common::Enum>;
}
