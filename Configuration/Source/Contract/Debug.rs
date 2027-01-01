//! # Debug: the debug-session contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `RegisterDebugConfigurationProvider`,
//!   `RegisterDebugAdapterDescriptorFactory`, `StartDebugging`, `SendCommand`
//!   and `StopDebugging`; each returns `Result<_, Common::Enum>`.
//! - `GetDebugSessions`, `GetBreakpoints`, `FetchDebugTasks`,
//!   `GetActiveDebugSession`, `GetActiveStackItem` and `GetActiveDebugConsole`
//!   are provided methods defaulting to an empty/absent answer;
//!   `AddBreakpoints`, `RemoveBreakpoints`,
//!   `RegisterDebugAdapterTrackerFactory`,
//!   `RegisterDebugVisualizationProvider`,
//!   `RegisterDebugVisualizationTreeProvider` and `Evaluate` default to
//!   `Common::Enum::NotImplemented` so an implementation that does not wire the
//!   extended debug surface still satisfies the contract.
//! - `ResolveDebugConfiguration`, `ProvideDebugConfigurations`,
//!   `OnDidChangeBreakpoints`, `OnDidStartDebugSession`,
//!   `OnDidTerminateDebugSession`, `OnDidChangeActiveDebugSession` and
//!   `OnDidReceiveDebugSessionCustomEvent` are provided methods with honest
//!   empty/absent defaults or `Common::Enum::NotImplemented`.
//! - `MUST NOT` name a concrete adapter: the contract depends only on
//!   `Environment::RuntimeEnvironment` (mechanism: trait bound).
//! - Refuses a failed debug operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not define the DAP command set or validate `Command`, `Configuration`
//!   or `Arguments`; implementations own them.
//! - Does not store session state itself: `StartDebugging` returns a session ID
//!   string and later calls name it.
//! - Does not deliver event payloads itself: the `OnDid*` subscriptions record
//!   a listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and event
//!   delivery is out-of-band through the Sky event channel and the extension
//!   host proxies.

/// Data transfer objects for the debug surface.
#[path = "Debug/DTO.rs"]
pub mod DTO;

/// An abstract service contract for an environment component that can manage
/// the entire debug lifecycle, from configuration resolution to session
/// control.
#[async_trait]
pub trait ContractDebug: Environment::RuntimeEnvironment + Send + Sync {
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

		DebugType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon>;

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

		DebugType: String,

		FactoryHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon>;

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

		FolderURI: Option<Url>,

		Configuration: Value,
	) -> Result<String, Common::ErrorCommon>;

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

		SessionID: String,

		Command: String,

		Arguments: Value,
	) -> Result<Value, Common::ErrorCommon>;

	/// Terminates an active debugging session.
	///
	/// # Parameters
	/// * `SessionID`: The unique ID of the session to stop.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the session cannot be stopped.
	async fn StopDebugging(
		&self,

		SessionID: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns every debug session.
	///
	/// Defaults to an empty list when the implementation does not track
	/// sessions.
	async fn GetDebugSessions(
		&self,
	) -> Result<Vec<Value>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Returns every breakpoint.
	///
	/// Defaults to an empty list when the implementation does not track
	/// breakpoints.
	async fn GetBreakpoints(&self) -> Result<Vec<Value>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Adds breakpoints.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire breakpoint management.
	async fn AddBreakpoints(
		&self,

		Breakpoints: Vec<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = Breakpoints;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::AddBreakpoints".to_string(),
		})
	}

	/// Removes breakpoints.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire breakpoint management.
	async fn RemoveBreakpoints(
		&self,

		Breakpoints: Vec<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = Breakpoints;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::RemoveBreakpoints".to_string(),
		})
	}

	/// Registers a debug adapter tracker factory.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire tracker factories.
	async fn RegisterDebugAdapterTrackerFactory(
		&self,

		DebugType: String,

		FactoryHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (DebugType, FactoryHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::RegisterDebugAdapterTrackerFactory"
				.to_string(),
		})
	}

	/// Registers a debug visualization provider.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire visualization providers.
	async fn RegisterDebugVisualizationProvider(
		&self,

		DebugType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (DebugType, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::RegisterDebugVisualizationProvider"
				.to_string(),
		})
	}

	/// Registers a debug visualization tree provider.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire visualization tree providers.
	async fn RegisterDebugVisualizationTreeProvider(
		&self,

		DebugType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (DebugType, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::RegisterDebugVisualizationTreeProvider"
				.to_string(),
		})
	}

	/// Evaluates `Expression` in a debug session frame.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire evaluation.
	async fn Evaluate(
		&self,

		SessionID: String,

		FrameID: Option<u32>,

		Expression: String,

		Context: Option<String>,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = (SessionID, FrameID, Expression, Context);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::Evaluate".to_string(),
		})
	}

	/// Returns the debug tasks (`fetchDebugTasks`).
	///
	/// Defaults to an empty list when the implementation does not expose
	/// debug tasks.
	async fn FetchDebugTasks(&self) -> Result<Vec<Value>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Returns the active debug session, or `None`.
	async fn GetActiveDebugSession(
		&self,
	) -> Result<Option<Value>, Common::ErrorCommon> {
		Ok(None)
	}

	/// Returns the active stack item, or `None`.
	async fn GetActiveStackItem(
		&self,
	) -> Result<Option<Value>, Common::ErrorCommon> {
		Ok(None)
	}

	/// Returns the active debug console state, or `None`.
	async fn GetActiveDebugConsole(
		&self,
	) -> Result<Option<Value>, Common::ErrorCommon> {
		Ok(None)
	}

	/// Resolves a debug configuration before a session starts.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire
	/// configuration resolution.
	async fn ResolveDebugConfiguration(
		&self,

		FolderURI: Option<Url>,

		Configuration: Value,
	) -> Result<Option<Value>, Common::ErrorCommon> {
		let _ = (FolderURI, Configuration);

		Ok(None)
	}

	/// Returns the debug configurations contributed for `DebugType`.
	///
	/// Defaults to an empty list when the implementation does not wire
	/// configuration providers.
	async fn ProvideDebugConfigurations(
		&self,

		DebugType: String,

		FolderURI: Option<Url>,
	) -> Result<Vec<Value>, Common::ErrorCommon> {
		let _ = (DebugType, FolderURI);

		Ok(Vec::new())
	}

	/// Subscribes to `debug.onDidChangeBreakpoints` for `ListenerHandle`.
	async fn OnDidChangeBreakpoints(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::OnDidChangeBreakpoints".to_string(),
		})
	}

	/// Subscribes to `debug.onDidStartDebugSession` for `ListenerHandle`.
	async fn OnDidStartDebugSession(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::OnDidStartDebugSession".to_string(),
		})
	}

	/// Subscribes to `debug.onDidTerminateDebugSession` for `ListenerHandle`.
	async fn OnDidTerminateDebugSession(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::OnDidTerminateDebugSession".to_string(),
		})
	}

	/// Subscribes to `debug.onDidChangeActiveDebugSession` for
	/// `ListenerHandle`.
	async fn OnDidChangeActiveDebugSession(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::OnDidChangeActiveDebugSession".to_string(),
		})
	}

	/// Subscribes to `debug.onDidReceiveDebugSessionCustomEvent` for
	/// `ListenerHandle`.
	async fn OnDidReceiveDebugSessionCustomEvent(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Debug::OnDidReceiveDebugSessionCustomEvent"
				.to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
