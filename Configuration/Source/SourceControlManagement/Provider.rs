//! # SourceControlManagement::Provider: the SCM contract
//!
//! ## Contract
//!
//! - `CreateSourceControl(ProviderData) -> Result<u32, Common::Enum>`:
//!   registers a provider from the `DTO::Create` JSON and returns its handle.
//! - `DisposeSourceControl(ProviderHandle) -> Result<(), Common::Enum>`:
//!   removes the provider and its groups.
//! - `UpdateSourceControl(ProviderHandle, UpdateData) -> Result<(),
//!   Common::Enum>`: applies the `DTO::Update` properties to the provider.
//! - `UpdateSourceControlGroup(ProviderHandle, GroupData) -> Result<(),
//!   Common::Enum>`: applies the `DTO::GroupUpdate` state to one group.
//! - `RegisterInputBox(ProviderHandle, InputBoxData) -> Result<(),
//!   Common::Enum>`: sets the `DTO::InputBox` state for the provider.
//! - `MUST` allocate the provider handle in the host and return it: the handle
//!   is an output, not an input (mechanism: `Result<u32, _>`).
//!
//! ## Limits
//!
//! - Does not validate or rewrite the provider identifier the extension
//!   supplies in `DTO::Create::Struct::ID`: the extension chooses it.
//! - Does not render the repository view or model the DTO shapes: each DTO
//!   travels as an opaque `serde_json::Value`.
//! - Does not define which backend stores providers or groups.

use async_trait::async_trait;

use serde_json::Value;

use crate::{Environment, Error::Common};

/// An abstract service contract for an environment component that can manage
/// Source Control Management providers contributed by extensions.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {

	/// Creates a new Source Control provider in the host.
	///
	/// # Parameters
	/// * `ProviderData`: A DTO containing metadata about the provider, such as
	///   its `ID`, `Label`, `RootURI` and optional `Handle`.
	///
	/// # Returns
	/// A `Result` containing a unique handle (`u32`) for the new provider.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot register the provider.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot remove the provider.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot apply the update.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot apply the group
	/// update.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot register the input box
	/// state.
	async fn RegisterInputBox(
		&self,

		ProviderHandle:u32,

		// DTO: SourceControlManagement::DTO::InputBox
		InputBoxData:Value,
	) -> Result<(), Common::Enum>;
}
