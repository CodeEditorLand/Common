//! # Command::Execute: run a command by identifier
//!
//! ## Contract
//!
//! - `Fn(CommandIdentifier, Argument) -> Action::EffectActionRow<Arc<dyn
//!   Executor::CommandExecutor>, Common::Enum, Value>`: runs the command named
//!   by `CommandIdentifier` with `Argument` and resolves with the command's
//!   return value.
//! - `MUST` pass `CommandIdentifier` through verbatim: the effect neither
//!   translates nor invents a command name (mechanism: the `String` is
//!   forwarded unchanged).
//! - `MUST NOT` name a concrete executor: the capability is `Arc<dyn
//!   Executor::CommandExecutor>` (mechanism: type).
//!
//! ## Limits
//!
//! - Does not check that `CommandIdentifier` is registered; the host's
//!   `ExecuteCommand` reports an unknown command as `Common::Enum`.

/// Creates an effect that runs the registered command named by
/// `CommandIdentifier` (e.g. "FileSystem.ReadFile") with `Argument` and
/// resolves with the command's return value.
///
/// Resolves to `Common::Enum` when the host's `ExecuteCommand` reports an
/// unknown command or a failed execution.
pub fn Fn(
	CommandIdentifier: String,

	Argument: Value,
) -> Action::EffectActionRow<
	Arc<dyn Executor::CommandExecutor>,
	Common::ErrorCommon,
	Value,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Executor::CommandExecutor>| {
			let CommandIdentifierClone = CommandIdentifier.clone();

			let ArgumentClone = Argument.clone();

			Box::pin(async move {
				Capability
					.ExecuteCommand(CommandIdentifierClone, ArgumentClone)
					.await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::Executor;
use crate::{Effect::Action, Error::Common};
