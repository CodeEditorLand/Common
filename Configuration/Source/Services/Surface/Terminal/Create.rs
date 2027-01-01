//! # Terminal::Create: open a terminal
//!
//! ## Contract
//!
//! - `Fn(OptionsValue) -> Action::EffectActionRow<Arc<dyn
//!   Provider::TerminalProviderTrait>, Common::Enum, Value>`: builds an effect
//!   that calls `Provider::TerminalProviderTrait::CreateTerminal` with the
//!   options when executed.
//! - `MUST` pass `OptionsValue` through verbatim to the capability (mechanism:
//!   the same `Value` is cloned into the closure).
//!
//! ## Limits
//!
//! - Does not name a concrete PTY backend: the effect is generic over the
//!   `Provider::TerminalProviderTrait` capability.
//! - Does not reshape or validate `TerminalOptions`; the `Value` crosses the
//!   wire as supplied.
//!
//! Because: creating a terminal is a host capability, not a UI action; the
//! effect names the request and the environment spawns the PTY and returns its
//! identity.

/// Creates an effect that, when executed, will create a new terminal instance
/// based on the provided options.
///
/// The effect uses the `Provider` capability from the environment to perform
/// the actual creation, which typically involves spawning a new
/// pseudo-terminal (PTY) process.
///
/// # Parameters
/// * `OptionsValue`: A `serde_json::Value` representing the `TerminalOptions`
///   DTO, containing properties like the name, shell path, and arguments for
///   the terminal.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with a JSON `Value` containing
/// details of the newly created terminal, such as its ID and process ID (PID).
pub fn Fn(
	OptionsValue: Value,
) -> Action::EffectActionRow<
	Arc<dyn Provider::TerminalProviderTrait>,
	Common::ErrorCommon,
	Value,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::TerminalProviderTrait>| {
			let OptionsClone = OptionsValue.clone();

			Box::pin(
				async move { Capability.CreateTerminal(OptionsClone).await },
			)
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};
