//! # Command::Unregister: remove a sidecar-contributed command
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, unregisters a command that was
//! previously registered by a sidecar process.
//!
//! ## Why it exists
//!
//! An extension that is deactivated or that disposes of a registration must
//! leave no stale command behind. The effect is the one way to withdraw one.
//!
//! ## What it refuses
//!
//! - A silent success: the host reports failure when the registration is not
//!   its to remove.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Executor;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will unregister a command from the
/// host's command registry.
///
/// # Parameters
///
/// * `SideCarIdentifier`: The unique ID of the sidecar that originally
///   registered the command.
/// * `CommandIdentifier`: The unique ID of the command to unregister.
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
				.UnregisterCommand(
					SideCarIdentifierClone,
					CommandIdentifierClone,
				)
				.await
		})
	}))
}
