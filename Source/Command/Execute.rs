//! # Command::Execute: run a command by identifier
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, runs a registered command by its
//! unique identifier.
//!
//! ## Why it exists
//!
//! The caller states what it wants done; the environment supplies the executor.
//! The effect reaches the command surface through the `Executor` contract, so a
//! native handler and a proxied sidecar handler are dispatched the same way.
//!
//! ## What it refuses
//!
//! - A concrete executor: the effect is generic over the capability.
//! - An invented command name: the identifier is passed through verbatim.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;

use super::Executor;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will run a command by its unique
/// identifier.
///
/// # Parameters
///
/// * `CommandIdentifier`: The unique ID of the command to execute (e.g.,
///   "FileSystem.ReadFile").
/// * `Argument`: A `serde_json::Value` containing the arguments for the
///   command.
///
/// # Returns
///
/// An `Action::Struct` that resolves with the command's return value as a
/// `serde_json::Value`, or a `Error::Common::Enum` if the command is not found or fails
/// during execution.
pub fn Fn(
	CommandIdentifier:String,

	Argument:Value,
) -> Action::Struct<Arc<dyn Executor::Trait>, Common::Enum, Value> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Executor::Trait>| {
		let CommandIdentifierClone = CommandIdentifier.clone();

		let ArgumentClone = Argument.clone();

		Box::pin(async move {
			Capability
				.ExecuteCommand(CommandIdentifierClone, ArgumentClone)
				.await
		})
	}))
}
