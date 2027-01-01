//! # Command::Register: register a sidecar-contributed command
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier, CommandIdentifier) ->
//!   Action::EffectActionRow<Arc<dyn Executor::CommandExecutor>, Common::Enum,
//!   ()>`: registers the command named by `CommandIdentifier` as implemented by
//!   the sidecar named by `SideCarIdentifier`.
//! - `MUST` forward both identifiers unchanged to the host's `RegisterCommand`
//!   (mechanism: the effect only clones and passes them).
//! - Refuses a failed registration: the host's `Common::Enum` is propagated
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not check that `SideCarIdentifier` names a live sidecar, nor that
//!   `CommandIdentifier` is unique; the host decides both.
//! - Does not register a native Rust command; that registration is direct.

/// Creates an effect that registers the command named by `CommandIdentifier`
/// (e.g. "MyExtension.DoSomething") as implemented in the sidecar named by
/// `SideCarIdentifier`.
///
/// Propagates the host's `Common::Enum` when `RegisterCommand` fails.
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
					.RegisterCommand(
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
