//! # SourceControlManagement::Provider: the SCM contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can manage
//! Source Control Management providers contributed by extensions: create,
//! dispose, update, update a group, and register the input box.
//!
//! ## Why it exists
//!
//! An extension contributes a repository view; the host renders it. One
//! contract names the provider and its groups, so a version-control backend
//! never learns which viewlet draws it.
//!
//! ## What it refuses
//!
//! - A provider-owned handle: the host allocates and returns it.
//! - A renamed identifier: the id the extension chose keys the registry.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can manage
/// Source Control Management providers contributed by extensions.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Creates a new Source Control provider in the host.
	///
	/// # Parameters
	/// * `ProviderData`: A DTO containing metadata about the provider, such as
	///   its ID, label, and root URI.
	///
	/// # Returns
	/// A `Result` containing a unique handle (`u32`) for the new provider.
	async fn CreateSourceControl(
		&self,

		// DTO: SourceControlManagement::DTO::Create
		ProviderData:Value,
	) -> Result<u32, Common::Enum>;

	/// Disposes of a Source Control provider, removing it and its groups from
	/// the UI.
	///
	/// # Parameters
	/// * `ProviderHandle`: The handle of the provider to dispose.
	async fn DisposeSourceControl(
		&self,

		ProviderHandle:u32,
	) -> Result<(), Common::Enum>;

	/// Updates the core properties of a Source Control provider.
	///
	/// This is used to update properties like the commit message template, the
	/// count badge, and the accept command.
	///
	/// # Parameters
	/// * `ProviderHandle`: The handle of the provider to update.
	/// * `UpdateData`: A DTO containing the properties to update.
	async fn UpdateSourceControl(
		&self,

		ProviderHandle:u32,

		// DTO: SourceControlManagement::DTO::Update
		UpdateData:Value,
	) -> Result<(), Common::Enum>;

	/// Updates the properties of a Source Control resource group
	/// (e.g., "Changes").
	///
	/// This can update the group's label, hide state, and its list of
	/// resources.
	///
	/// # Parameters
	/// * `ProviderHandle`: The handle of the provider that owns the group.
	/// * `GroupData`: A DTO containing the updated state of the group.
	async fn UpdateSourceControlGroup(
		&self,

		ProviderHandle:u32,

		// DTO: SourceControlManagement::DTO::GroupUpdate
		GroupData:Value,
	) -> Result<(), Common::Enum>;

	/// Registers or updates the Source Control input box for a provider.
	///
	/// # Parameters
	/// * `ProviderHandle`: The handle of the provider.
	/// * `InputBoxData`: A DTO containing the state of the input box (e.g.,
	///   value, placeholder).
	async fn RegisterInputBox(
		&self,

		ProviderHandle:u32,

		// DTO: SourceControlManagement::DTO::InputBox
		InputBoxData:Value,
	) -> Result<(), Common::Enum>;
}
