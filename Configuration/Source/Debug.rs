//! # Debug: the debug-session contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares
//!   `RegisterDebugConfigurationProvider`,
//!   `RegisterDebugAdapterDescriptorFactory`, `StartDebugging`, `SendCommand`
//!   and `StopDebugging`; each returns `Result<_, Common::Enum>`.
//! - `MUST NOT` name a concrete adapter: the contract depends only on
//!   `Environment::Trait` (mechanism: trait bound).
//! - Refuses a failed debug operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not define the DAP command set or validate `Command`, `Configuration`
//!   or `Arguments`; implementations own them.
//! - Does not store session state itself: `StartDebugging` returns a session ID
//!   string and later calls name it.

use async_trait::async_trait;

use serde_json::Value;

use url::Url;

use crate::{Environment, Error::Common};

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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the registration.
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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the registration.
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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the session cannot be started.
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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the command cannot be sent.
	async fn SendCommand(
		&self,

		SessionID:String,

		Command:String,

		Arguments:Value,
	) -> Result<Value, Common::Enum>;

	/// Terminates an active debugging session.
	///
	/// # Parameters
	/// * `SessionID`: The unique ID of the session to stop.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the session cannot be stopped.
	async fn StopDebugging(&self, SessionID:String)

	-> Result<(), Common::Enum>;
}
