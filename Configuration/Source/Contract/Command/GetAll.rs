//! # Command::GetAll: list every registered command
//!
//! ## Contract
//!
//! - `Fn() -> Action::EffectActionRow<Arc<dyn Executor::CommandExecutor>,
//!   Common::Enum, Vec<String>>`: returns the command identifiers the host
//!   reports through `GetAllCommands`.
//! - `MUST NOT` filter or reshape the list: it forwards the host's
//!   `Vec<String>` unchanged (mechanism: the effect takes no filter input).
//!
//! ## Limits
//!
//! - Does not guarantee order or membership: the host's registry decides both.

/// Creates an effect that retrieves every currently registered command
/// identifier from the host's `GetAllCommands`, native and sidecar-proxied
/// alike.
///
/// Propagates the host's `Common::Enum` when `GetAllCommands` fails.
pub fn Fn() -> Action::EffectActionRow<
	Arc<dyn Executor::CommandExecutor>,
	Common::ErrorCommon,
	Vec<String>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Executor::CommandExecutor>| {
			Box::pin(async move { Capability.GetAllCommands().await })
		},
	))
}

use std::sync::Arc;

use super::Executor;
use crate::{Effect::Action, Error::Common};
