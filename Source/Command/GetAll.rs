//! # Command::GetAll: list every registered command
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, returns every currently registered
//! command identifier.
//!
//! ## Why it exists
//!
//! The command palette and programmatic callers both need the registry. One
//! effect reads it through the `Executor` contract instead of each caller
//! reaching into the host.
//!
//! ## What it refuses
//!
//! - A filtered view: the effect returns the registry as the host holds it.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Executor;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will retrieve a list of all currently
/// registered command identifiers.
///
/// Includes both native commands implemented in Rust and proxied commands
/// contributed by external sidecars.
///
/// # Returns
///
/// An `Action::Struct` that resolves with a `Vec<String>` of command
/// identifiers.
pub fn Fn() -> Action::Struct<Arc<dyn Executor::Trait>, Common::Enum, Vec<String>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Executor::Trait>| {
		Box::pin(async move { Capability.GetAllCommands().await })
	}))
}
