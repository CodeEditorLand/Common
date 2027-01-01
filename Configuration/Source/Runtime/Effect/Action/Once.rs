//! # Effect::Action::Once: an operation that runs exactly once
//!
//! ## Contract
//!
//! - `Struct<TCapability, TError, TOutput>` owns its `FnOnce` until `Execute`
//!   consumes it.
//! - `Struct::New(Function) -> Self` stores the function directly.
//! - `Struct::Execute(self, Capability: TCapability) -> Result<TOutput,
//!   TError>` calls the stored function and awaits it.
//! - `MUST` move captured arguments: `New` takes a `FnOnce` (mechanism:
//!   `FnOnce` bound).
//! - Refuses a second execution: `Execute` takes `self` by value and the type
//!   is not `Clone` (mechanism: type).
//!
//! ## Limits
//!
//! - Does not make execution idempotent: a retry after an uncertain commit is
//!   still a separate decision (see `Transport::Retry::Decision`).
//!
//! Because: `Action::EffectActionRow` is replayable and clones captured arguments on
//! every `Apply`; a request executed once can move them instead.

/// A one-shot asynchronous operation.
pub struct ActionOnce<TCapability, TError, TOutput> {

	/// The wrapped function; owning it directly makes "already taken"
	/// unrepresentable, so `Execute` needs no runtime presence check.
	Function: Box<
		dyn FnOnce(
				TCapability,
			) -> Pin<
				Box<dyn Future<Output = Result<TOutput, TError>> + Send>,

			> + Send,

	>,
}

/// Creates a one-shot action from a function that consumes its arguments.
mod New;

/// Executes the action with the provided capability, consuming it.
mod Execute;

/// Proves one-shot execution yields the wrapped result and moves captured
/// payloads rather than cloning them.
#[cfg(test)]
mod Test;

use std::{future::Future, pin::Pin};
