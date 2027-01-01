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
//! - `GetSourceControls`, `SetActiveProvider` and `RegisterQuickDiffProvider`
//!   are provided methods defaulting to an empty list or
//!   `Common::Enum::NotImplemented` so an implementation that does not wire the
//!   extended SCM surface still satisfies the contract.
//! - `GetSourceControlGroups`, `GetSourceControlResources`,
//!   `GetQuickDiffProviders`, `UnregisterQuickDiffProvider`,
//!   `OnDidChangeSourceControlInputBox` and
//!   `OnDidChangeSourceControlResourceGroup` are provided methods with honest
//!   empty defaults or `Common::Enum::NotImplemented`.
//! - `MUST` allocate the provider handle in the host and return it: the handle
//!   is an output, not an input (mechanism: `Result<u32, _>`).
//!
//! ## Limits
//!
//! - Does not validate or rewrite the provider identifier the extension
//!   supplies in `DTO::Create::DTOCreate::ID`: the extension chooses it.
//! - Does not render the repository view or model the DTO shapes: each DTO
//!   travels as an opaque `serde_json::Value`.
//! - Does not define which backend stores providers or groups.
//! - Does not deliver event payloads itself: the `OnDidChange*` subscriptions
//!   record a listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel and extension host proxies.

/// An abstract service contract for an environment component that can manage
/// Source Control Management providers contributed by extensions.
#[async_trait]
pub trait SourceControlManagementProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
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
		ProviderData: Value,
	) -> Result<u32, Common::ErrorCommon>;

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

		ProviderHandle: u32,
	) -> Result<(), Common::ErrorCommon>;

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

		ProviderHandle: u32,

		// DTO: SourceControlManagement::DTO::Update
		UpdateData: Value,
	) -> Result<(), Common::ErrorCommon>;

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

		ProviderHandle: u32,

		// DTO: SourceControlManagement::DTO::GroupUpdate
		GroupData: Value,
	) -> Result<(), Common::ErrorCommon>;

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

		ProviderHandle: u32,

		// DTO: SourceControlManagement::DTO::InputBox
		InputBoxData: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns every registered source control provider.
	async fn GetSourceControls(
		&self,
	) -> Result<Vec<Value>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Marks the provider identified by `ProviderHandle` as active.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire active-provider selection.
	async fn SetActiveProvider(
		&self,

		ProviderHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ProviderHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "SourceControlManagement::SetActiveProvider"
				.to_string(),
		})
	}

	/// Registers a quick-diff provider for source control.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-diff providers.
	async fn RegisterQuickDiffProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "SourceControlManagement::RegisterQuickDiffProvider"
				.to_string(),
		})
	}

	/// Returns every resource group registered for `ProviderHandle`.
	async fn GetSourceControlGroups(
		&self,

		ProviderHandle: u32,
	) -> Result<Vec<DTO::Group::DTOGroup>, Common::ErrorCommon> {
		let _ = ProviderHandle;

		Ok(Vec::new())
	}

	/// Returns every resource of the group `GroupIdentifier` under
	/// `ProviderHandle`.
	async fn GetSourceControlResources(
		&self,

		ProviderHandle: u32,

		GroupIdentifier: String,
	) -> Result<Vec<DTO::Resource::DTOResource>, Common::ErrorCommon> {
		let _ = (ProviderHandle, GroupIdentifier);

		Ok(Vec::new())
	}

	/// Returns every registered quick-diff provider.
	async fn GetQuickDiffProviders(
		&self,
	) -> Result<
		Vec<DTO::QuickDiff::QuickDiffProvider::QuickDiffQuickDiffProvider>,
		Common::ErrorCommon,
	> {
		Ok(Vec::new())
	}

	/// Removes the quick-diff provider identified by `ProviderHandle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-diff providers.
	async fn UnregisterQuickDiffProvider(
		&self,

		ProviderHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ProviderHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "SourceControlManagement::UnregisterQuickDiffProvider"
				.to_string(),
		})
	}

	/// Subscribes to source-control input-box changes for `ListenerHandle`.
	async fn OnDidChangeSourceControlInputBox(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName:
				"SourceControlManagement::OnDidChangeSourceControlInputBox"
					.to_string(),
		})
	}

	/// Subscribes to source-control resource-group changes for
	/// `ListenerHandle`.
	async fn OnDidChangeSourceControlResourceGroup(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName:
				"SourceControlManagement::OnDidChangeSourceControlResourceGroup"
					.to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use super::DTO;
use crate::{Environment, Error::Common};
