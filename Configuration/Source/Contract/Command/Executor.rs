//! # Command::Executor: the command service contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `ExecuteCommand`, `RegisterCommand`, `UnregisterCommand` and
//!   `GetAllCommands`; each returns `Result<_, Common::Enum>`.
//! - `MUST` route every command operation through these four methods: a native
//!   Rust command and a sidecar-proxied command are both reached here
//!   (mechanism: the trait is the only capability the `Command` effects
//!   accept).
//! - `MUST NOT` name a concrete host in the contract: the effects hold `Arc<dyn
//!   Executor::CommandExecutor>` (mechanism: type).
//!
//! ## Limits
//!
//! - Does not prescribe how commands are stored or dispatched, nor the shape of
//!   a command's `Argument`; the implementation owns both.

/// An abstract service contract for an environment component that can execute
/// and manage commands within the application.
///
/// Implemented by `MountainEnvironment`, which owns the registry that serves
/// the command palette and programmatic execution.
#[async_trait]
pub trait CommandExecutor:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Executes a command with the given identifier and arguments.
	///
	/// `Argument` is a `serde_json::Value` holding the command's arguments.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the command is unknown or fails during
	/// execution.
	async fn ExecuteCommand(
		&self,

		CommandIdentifier: String,

		Argument: Value,
	) -> Result<Value, Common::ErrorCommon>;

	/// Registers a command that is implemented in an external sidecar process.
	///
	/// `SideCarIdentifier` names the sidecar where the command logic resides;
	/// `CommandIdentifier` is the command's unique ID.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the registration.
	async fn RegisterCommand(
		&self,

		SideCarIdentifier: String,

		CommandIdentifier: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Unregisters a command previously registered by a sidecar.
	///
	/// `SideCarIdentifier` names the sidecar that registered the command;
	/// `CommandIdentifier` is the command's unique ID.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the removal.
	async fn UnregisterCommand(
		&self,

		SideCarIdentifier: String,

		CommandIdentifier: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Retrieves the identifiers of all currently registered commands, native
	/// and sidecar-proxied alike.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host cannot produce the list.
	async fn GetAllCommands(&self) -> Result<Vec<String>, Common::ErrorCommon>;
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
