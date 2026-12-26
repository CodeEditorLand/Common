//! # ExtensionManagement: the extension-discovery contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares
//!   `ScanForExtensions(&self) -> Result<(), Common::Enum>`,
//!   `GetExtensions(&self) -> Result<Vec<Value>, Common::Enum>` and
//!   `GetExtension(&self, ExtensionID: String) -> Result<Option<Value>,
//!   Common::Enum>`.
//! - `MUST` identify an extension by the shipped `ExtensionID` string
//!   (mechanism: `GetExtension` takes `ExtensionID: String`).
//! - `MUST NOT` expose a concrete store: the contract returns parsed JSON
//!   metadata (mechanism: `Vec<Value>` / `Option<Value>` return types).
//! - Refuses a failed scan or lookup with `Common::Enum` (mechanism: `Result`).
//! - `ActivateExtension`, `DeactivateExtension`, `InstallExtension`,
//!   `UninstallExtension` and `SetExtensionEnabled` default to an honest
//!   `Common::Enum::NotImplemented` refusal; `GetExtensionManifest` defaults to
//!   `Ok(None)` and `GetAllExtensions` defaults to an empty list.
//!
//! ## Limits
//!
//! - Does not define the extension directories or the parsing rules;
//!   implementations own them.
//! - Does not guarantee scan order or that an unscanned extension is present.

/// An abstract service contract for an environment component that can discover,
/// parse, and provide information about installed extensions.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {

	/// Scans the predefined extension directories, parses the `package.json`
	/// for each found extension, and populates the internal state with the
	/// results.
	///
	/// This is typically a long-running operation that should be performed
	/// during application startup.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the scan fails.
	async fn ScanForExtensions(&self) -> Result<(), Common::Enum>;

	/// Retrieves the metadata for all successfully scanned extensions.
	///
	/// # Returns
	///
	/// A `Result` containing a `Vec<Value>`, where each `Value` is a JSON
	/// object representing an extension's `package.json` content.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the scanned metadata cannot be read.
	async fn GetExtensions(&self) -> Result<Vec<Value>, Common::Enum>;

	/// Retrieves the metadata for a single extension, identified by its ID
	/// (e.g., "vscode.typescript-language-features").
	///
	/// # Parameters
	/// * `ExtensionID`: The unique identifier of the extension to retrieve.
	///
	/// # Returns
	///
	/// A `Result` containing an `Option<Value>`. `Some(Value)` if the extension
	/// was found, `None` otherwise.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the lookup fails.
	async fn GetExtension(
		&self,

		ExtensionID:String,
	) -> Result<Option<Value>, Common::Enum>;

	/// Returns every extension, optionally including disabled ones.
	///
	/// Defaults to an empty list when the implementation does not expose a
	/// separate all-extensions view.
	async fn GetAllExtensions(
		&self,

		IncludeDisabled:bool,
	) -> Result<Vec<Value>, Common::Enum> {
		let _ = IncludeDisabled;

		Ok(Vec::new())
	}

	/// Returns the parsed `package.json` manifest for `ExtensionID`, or
	/// `None`.
	async fn GetExtensionManifest(
		&self,

		ExtensionID:String,
	) -> Result<Option<Value>, Common::Enum> {
		let _ = ExtensionID;

		Ok(None)
	}

	/// Activates `ExtensionID` and returns the extension's activation result.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire extension activation.
	async fn ActivateExtension(
		&self,

		ExtensionID:String,
	) -> Result<Value, Common::Enum> {
		let _ = ExtensionID;

		Err(Common::Enum::NotImplemented {
			FeatureName:"ExtensionManagement::ActivateExtension".to_string(),
		})
	}

	/// Deactivates `ExtensionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire extension deactivation.
	async fn DeactivateExtension(
		&self,

		ExtensionID:String,
	) -> Result<(), Common::Enum> {
		let _ = ExtensionID;

		Err(Common::Enum::NotImplemented {
			FeatureName:"ExtensionManagement::DeactivateExtension".to_string(),
		})
	}

	/// Installs `ExtensionID`, optionally at `Version`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire extension installation.
	async fn InstallExtension(
		&self,

		ExtensionID:String,

		Version:Option<String>,
	) -> Result<(), Common::Enum> {
		let _ = (ExtensionID, Version);

		Err(Common::Enum::NotImplemented {
			FeatureName:"ExtensionManagement::InstallExtension".to_string(),
		})
	}

	/// Uninstalls `ExtensionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire extension uninstallation.
	async fn UninstallExtension(
		&self,

		ExtensionID:String,
	) -> Result<(), Common::Enum> {
		let _ = ExtensionID;

		Err(Common::Enum::NotImplemented {
			FeatureName:"ExtensionManagement::UninstallExtension".to_string(),
		})
	}

	/// Enables or disables `ExtensionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire extension enablement.
	async fn SetExtensionEnabled(
		&self,

		ExtensionID:String,

		Enabled:bool,
	) -> Result<(), Common::Enum> {
		let _ = (ExtensionID, Enabled);

		Err(Common::Enum::NotImplemented {
			FeatureName:"ExtensionManagement::SetExtensionEnabled".to_string(),
		})
	}
}

use async_trait::async_trait;

use serde_json::Value;

use crate::{Environment, Error::Common};
