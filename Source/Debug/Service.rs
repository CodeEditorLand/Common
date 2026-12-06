//! # Debug::Service: the debug-session contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can manage
//! the entire debug lifecycle, from configuration resolution to session
//! control.
//!
//! ## Why it exists
//!
//! Debugging spans three parties: the extension host resolves a
//! configuration, the adapter speaks DAP, and the UI drives it. One contract
//! is the seam the host implements so none of them knows the other two.
//!
//! ## What it refuses
//!
//! - A concrete adapter: the contract names the lifecycle, not the transport.
//! - A renamed DAP command: `SendCommand` carries the protocol spelling
//!   verbatim.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can manage
/// the entire debug lifecycle, from configuration resolution to session
/// control.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Registers a provider for resolving debug configurations from an
	/// extension.
	///
	/// # Parameters
	/// * `DebugType`: The type of debugger this provider is for (e.g., "node").
	/// * `ProviderHandle`: A unique handle assigned by the extension host for
	///   this provider.
	/// * `SideCarIdentifier`: The identifier of the sidecar (e.g.,
	///   "cocoon-main") hosting the provider.
	async fn RegisterDebugConfigurationProvider(
		&self,

		DebugType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Registers a factory for creating debug adapter descriptors from an
	/// extension.
	///
	/// # Parameters
	/// * `DebugType`: The type of debugger this factory is for.
	/// * `FactoryHandle`: A unique handle assigned by the extension host for
	///   this factory.
	/// * `SideCarIdentifier`: The identifier of the sidecar hosting the
	///   factory.
	async fn RegisterDebugAdapterDescriptorFactory(
		&self,

		DebugType:String,

		FactoryHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Starts a new debugging session based on a launch configuration.
	///
	/// # Parameters
	/// * `FolderURI`: The URI of the workspace folder context for this debug
	///   session.
	/// * `Configuration`: The `DebugConfiguration` DTO to use for launching.
	///
	/// # Returns
	/// A `Result` containing a unique session ID string on success.
	async fn StartDebugging(
		&self,

		FolderURI:Option<Url>,

		Configuration:Value,
	) -> Result<String, Common::Enum>;

	/// Sends a command to a running debug session. This corresponds to the
	/// Debug Adapter Protocol (DAP).
	///
	/// # Parameters
	/// * `SessionID`: The unique ID of the target debug session.
	/// * `Command`: The DAP command to send (e.g., "continue", "stepOver").
	/// * `Arguments`: A JSON value containing the arguments for the command.
	///
	/// # Returns
	/// A `Result` containing the JSON response from the debug adapter.
	async fn SendCommand(
		&self,

		SessionID:String,

		Command:String,

		Arguments:Value,
	) -> Result<Value, Common::Enum>;

	/// Terminates an active debugging session.
	///
	/// Removes the session from the active-session registry, fires a DAP
	/// `disconnect` request to the adapter if it is still alive, and emits an
	/// `$onDidTerminateDebugSession` notification so the UI can hide the
	/// debug toolbar.
	///
	/// # Parameters
	/// * `SessionID`: The unique ID of the session to stop. An empty string is
	///   treated as "stop the most recent session"; unknown IDs resolve to a
	///   no-op that still returns `Ok(())` so the extension promise resolves.
	async fn StopDebugging(&self, SessionID:String) -> Result<(), Common::Enum>;
}
