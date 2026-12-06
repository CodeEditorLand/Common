//! # Terminal::Create: open a terminal
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, creates a new integrated terminal
//! instance from the options the caller supplies.
//!
//! ## Why it exists
//!
//! Creating a terminal is a host capability, not a UI action. The effect names
//! the request; the environment spawns the PTY and returns its identity.
//!
//! ## What it refuses
//!
//! - A concrete PTY backend: the effect is generic over the capability.
//! - A reshaped option set: `TerminalOptions` crosses the wire verbatim.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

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
/// An `Action::Struct` that resolves with a JSON `Value` containing details of
/// the newly created terminal, such as its ID and process ID (PID).
pub fn Fn(
	OptionsValue:Value,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Value> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let OptionsClone = OptionsValue.clone();

		Box::pin(async move { Capability.CreateTerminal(OptionsClone).await })
	}))
}
