//! # Effect::Action: an asynchronous operation as a value
//!
//! ## Contract
//!
//! - `Struct<TCapability, TError, TOutput>` holds an `Arc`-shared
//!   `Fn(TCapability) -> Pin<Box<dyn Future<Output = Result<TOutput, TError>>
//!   + Send>>` in `Function`.
//! - `Struct::New(Function) -> Struct`: wraps a reusable closure.
//! - `Struct::Apply(&self, Capability: TCapability) -> Result<TOutput, TError>`
//!   where `TCapability: Clone`: runs the closure with the capability.
//! - `Struct::Map<TNewOutput, F>(self, _Function: F) -> Struct<TCapability,
//!   TError, TNewOutput>`: wraps the output with `F`.
//! - `Once::ActionOnce<TCapability, TError, TOutput>`: a one-shot sibling whose
//!   `New` takes a `FnOnce` and whose `Execute` consumes `self`.
//! - `MUST` move captured arguments for a one-shot operation:
//!   `Once::ActionOnce::New` takes a `FnOnce` (mechanism: `FnOnce` bound).
//! - Refuses a second execution of a one-shot action:
//!   `Once::ActionOnce::Execute` takes `self` by value and the type is not
//!   `Clone` (mechanism: type).
//!
//! ## Limits
//!
//! - Does not make an effect idempotent or retry-safe: single execution is not
//!   idempotence (see `Transport::Retry::Decision`).
//! - Does not capture or clone arguments: the wrapped closure decides what it
//!   clones on each `Apply`.

/// A one-shot asynchronous operation.
pub mod Once;

/// An action encapsulates an asynchronous operation as a first-class value.
///
/// Contains a closure that, when provided with its required capability
/// (`TCapability`), produces a `Future` yielding the operation's result. This
/// pattern cleanly separates the *definition* of an operation from its
/// *execution*.
///
/// # Type Parameters
///
/// * `TCapability`: The type of the capability (e.g., `Arc<dyn
///   FileSystem::Reader::ContractReader>`) that the effect's closure requires
///   to run.
/// * `TError`: The error type that the effect's operation can return.
/// * `TOutput`: The success output type of the effect's operation.
pub struct EffectActionRow<TCapability, TError, TOutput> {
	/// The wrapped asynchronous function. It is stored in an `Arc` to make the
	/// struct itself cheap to clone.
	pub Function: Arc<
		dyn Fn(
				TCapability,
			)
				-> Pin<Box<dyn Future<Output = Result<TOutput, TError>> + Send>>
			+ Send
			+ Sync,
	>,
}

/// Creates a new action from a given function closure.
mod New;

/// Applies the effect by executing its wrapped function with the capability.
mod Apply;

/// Transforms the output of an effect from `TOutput` to `TNewOutput`.
mod Map;

/// Clones the action by cloning the `Arc` pointer to the underlying function.
mod ImplClone;

use std::{future::Future, pin::Pin, sync::Arc};
