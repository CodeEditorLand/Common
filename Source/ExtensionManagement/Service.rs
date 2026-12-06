//! # ExtensionManagement::Service: the extension-discovery contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can
//! discover, parse, and provide information about installed extensions.
//!
//! ## Why it exists
//!
//! Extension discovery is a host capability: it reads directories, parses
//! `package.json` and holds the result. Every caller asks for the contract, so
//! the discovery strategy can change without a caller noticing.
//!
//! ## What it refuses
//!
//! - A concrete store: the contract returns the parsed metadata, not a handle
//!   into the host's state.
//! - A renamed identifier: `ExtensionID` is the spelling an extension ships.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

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
	async fn ScanForExtensions(&self) -> Result<(), Common::Enum>;

	/// Retrieves the metadata for all successfully scanned extensions.
	///
	/// # Returns
	///
	/// A `Result` containing a `Vec<Value>`, where each `Value` is a JSON
	/// object representing an extension's `package.json` content.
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
	async fn GetExtension(
		&self,

		ExtensionID:String,
	) -> Result<Option<Value>, Common::Enum>;
}
