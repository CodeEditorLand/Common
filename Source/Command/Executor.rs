//! # Command::Executor: the command service contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can execute
//! and manage commands within the application. Implemented by the concrete
//! `MountainEnvironment` to provide the core logic for the command palette and
//! programmatic command execution. Handles both native commands implemented in
//! Rust and proxied commands implemented in external sidecars.
//!
//! ## Why it exists
//!
//! A caller asks the environment for a capability, never for a concrete type.
//! The command surface is one capability among many, so it is one trait: the
//! effects in this context are generic over it and Mountain supplies the
//! implementation.
//!
//! ## What it refuses
//!
//! - A concrete type in the contract: the trait names capabilities, not the
//!   host that happens to provide them.
//! - A second dispatch path: every effect below reaches commands through this
//!   one contract.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can execute
/// and manage commands within the application.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Executes a command with the given identifier and arguments.
	///
	/// # Parameters
	///
	/// * `CommandIdentifier`: The unique ID of the command to execute.
	/// * `Argument`: A `serde_json::Value` containing the arguments for the
	///   command.
	///
	/// # Returns
	///
	/// A `Result` containing the command's return value as a
	/// `serde_json::Value` on success, or a `Error::Common::Enum` on failure.
	async fn ExecuteCommand(
		&self,

		CommandIdentifier:String,

		Argument:Value,
	) -> Result<Value, Common::Enum>;

	/// Registers a command that is implemented in an external sidecar process.
	///
	/// # Parameters
	///
	/// * `SideCarIdentifier`: The unique ID of the sidecar where the command
	///   logic resides.
	/// * `CommandIdentifier`: The unique ID of the command being registered.
	async fn RegisterCommand(
		&self,

		SideCarIdentifier:String,

		CommandIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Unregisters a previously registered command.
	async fn UnregisterCommand(
		&self,

		SideCarIdentifier:String,

		CommandIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Retrieves a list of all currently registered command identifiers.
	async fn GetAllCommands(&self) -> Result<Vec<String>, Common::Enum>;
}
