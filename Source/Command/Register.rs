//! # Command::Register: register a sidecar-contributed command
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, registers a command whose logic
//! lives in an external sidecar process.
//!
//! ## Why it exists
//!
//! The host must know about commands contributed by extensions so they appear
//! in the command palette and dispatch correctly. The effect is the one way a
//! sidecar announces one.
//!
//! ## What it refuses
//!
//! - A native command: a command implemented in Rust is registered directly,
//!   not through this effect.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Executor;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will register a command that is
/// implemented in a sidecar process like Cocoon.
///
/// # Parameters
///
/// * `SideCarIdentifier`: The unique ID of the sidecar where the command logic
///   resides.
/// * `CommandIdentifier`: The unique ID of the command itself (e.g.,
///   "MyExtension.DoSomething").
///
/// # Returns
///
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	SideCarIdentifier:String,

	CommandIdentifier:String,
) -> Action::Struct<Arc<dyn Executor::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Executor::Trait>| {
		let SideCarIdentifierClone = SideCarIdentifier.clone();

		let CommandIdentifierClone = CommandIdentifier.clone();

		Box::pin(async move {
			Capability
				.RegisterCommand(SideCarIdentifierClone, CommandIdentifierClone)
				.await
		})
	}))
}
