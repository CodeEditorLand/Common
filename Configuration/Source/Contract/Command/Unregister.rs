//! # Command::Unregister: remove a sidecar-contributed command
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier, CommandIdentifier) ->
//!   Action::EffectActionRow<Arc<dyn Executor::CommandExecutor>, Common::Enum,
//!   ()>`: withdraws the command named by `CommandIdentifier` from the sidecar
//!   named by `SideCarIdentifier`.
//! - `MUST` forward both identifiers unchanged to the host's
//!   `UnregisterCommand` (mechanism: the effect only clones and passes them).
//! - Refuses a failed removal: the host's `Common::Enum` is propagated
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not track whether the pair was ever registered; the host's
//!   `UnregisterCommand` decides what an unknown pair returns.

/// Creates an effect that withdraws the command named by `CommandIdentifier`
/// from the host's command registry, for the sidecar named by
/// `SideCarIdentifier`.
///
/// Propagates the host's `Common::Enum` when `UnregisterCommand` fails.
pub fn Fn(
	SideCarIdentifier: String,

	CommandIdentifier: String,
) -> Action::EffectActionRow<
	Arc<dyn Executor::CommandExecutor>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Executor::CommandExecutor>| {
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
		},
	))
}

use std::sync::Arc;

use super::Executor;
use crate::{Effect::Action, Error::Common};
