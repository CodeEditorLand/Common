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
//! - `Once::Struct<TCapability, TError, TOutput>`: a one-shot sibling whose
//!   `New` takes a `FnOnce` and whose `Execute` consumes `self`.
//! - `MUST` move captured arguments for a one-shot operation:
//!   `Once::Struct::New` takes a `FnOnce` (mechanism: `FnOnce` bound).
//! - Refuses a second execution of a one-shot action: `Once::Struct::Execute`
//!   takes `self` by value and the type is not `Clone` (mechanism: type).
//!
//! ## Limits
//!
//! - Does not make an effect idempotent or retry-safe: single execution is not
//!   idempotence (see `Transport::Retry::Decision`).
//! - Does not capture or clone arguments: the wrapped closure decides what it
//!   clones on each `Apply`.

use std::{future::Future, pin::Pin, sync::Arc};

pub mod Once {
	//! # Effect::Action::Once: an operation that runs exactly once
	//!
	//! ## Contract
	//!
	//! - `Struct<TCapability, TError, TOutput>` owns its `FnOnce` until
	//!   `Execute` consumes it.
	//! - `Struct::New(Function) -> Self` stores the function in `Some`.
	//! - `Struct::Execute(mut self, Capability: TCapability) -> Result<TOutput,
	//!   TError>` takes the function and awaits it.
	//! - `MUST` move captured arguments: `New` takes a `FnOnce` (mechanism:
	//!   `FnOnce` bound).
	//! - Refuses a second execution: `Execute` takes `self` by value and the
	//!   type is not `Clone` (mechanism: type).
	//!
	//! ## Limits
	//!
	//! - Does not make execution idempotent: a retry after an uncertain commit
	//!   is still a separate decision (see `Transport::Retry::Decision`).
	//!
	//! Because: `Action::Struct` is replayable and clones captured arguments on
	//! every `Apply`; a request executed once can move them instead.

	use std::{future::Future, pin::Pin};

	/// A one-shot asynchronous operation.
	pub struct Struct<TCapability, TError, TOutput> {
		/// The wrapped function. `None` only after `Execute` has taken it.
		Function: Option<
			Box<
				dyn FnOnce(
						TCapability,
					) -> Pin<
						Box<
							dyn Future<Output = Result<TOutput, TError>> + Send,

						>,

					> + Send,

			>,

		>,
	}

	impl<TCapability, TError, TOutput> Struct<TCapability, TError, TOutput> {
		/// Creates a one-shot action from a function that consumes its
		/// arguments.
		pub fn New(
			Function:Box<
				dyn FnOnce(
						TCapability,
					) -> Pin<
						Box<
							dyn Future<Output = Result<TOutput, TError>> + Send,

						>,

					> + Send,

			>,
		) -> Self {
			Self { Function:Some(Function) }
		}

		/// Executes the action with the provided capability, consuming it.
		///
		/// # Errors
		///
		/// Returns the effect's own `TError` from the wrapped function.
		///
		/// # Panics
		///
		/// Panics if the stored function was already taken; `Execute` consumes
		/// `self` and no other method clears it, so this is unreachable through
		/// the public API.
		pub async fn Execute(
			mut self,

			Capability:TCapability,
		) -> Result<TOutput, TError> {
			let Function = self
				.Function
				.take()
				.expect("a one-shot action executes exactly once");

			Function(Capability).await
		}
	}

	/// Proves one-shot execution yields the wrapped result and moves captured
	/// payloads rather than cloning them.
	#[cfg(test)]
	mod Test {
		use std::sync::{
			Arc,
			atomic::{AtomicUsize, Ordering},
		};

		use super::Struct;

		/// Executing a one-shot action returns the wrapped function's result.
		#[test]
		fn ExecutesOnce() {
			let Action = Struct::<u32, String, u32>::New(Box::new(|Value| {
				Box::pin(async move { Ok(Value + 1) })
			}));

			let Result = tokio::runtime::Runtime::new()
				.expect("runtime")
				.block_on(Action.Execute(41));

			assert_eq!(Result, Ok(42));
		}

		/// The captured payload is moved into the operation, not cloned: the
		/// drop counter reaches zero exactly once, after execution.
		#[test]
		fn ConsumesItsPayload() {
			let Drops = Arc::new(AtomicUsize::new(0));

			struct Payload(Arc<AtomicUsize>);

			impl Drop for Payload {
				fn drop(&mut self) { self.0.fetch_add(1, Ordering::SeqCst); }
			}

			let Owned = Payload(Arc::clone(&Drops));

			let Action =
				Struct::<(), String, usize>::New(Box::new(move |_| {
					let Owned = Owned;

					Box::pin(async move {
						drop(Owned);

						Ok(1)
					})
				}));

			assert_eq!(Drops.load(Ordering::SeqCst), 0);

			tokio::runtime::Runtime::new()
				.expect("runtime")
				.block_on(Action.Execute(()))
				.expect("execute");

			assert_eq!(Drops.load(Ordering::SeqCst), 1);
		}
	}
}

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
///   FileSystem::Reader::Trait>`) that the effect's closure requires to run.
/// * `TError`: The error type that the effect's operation can return.
/// * `TOutput`: The success output type of the effect's operation.
pub struct Struct<TCapability, TError, TOutput> {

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

impl<TCapability, TError, TOutput> Struct<TCapability, TError, TOutput> {

	/// Creates a new action from a given function closure.
	pub fn New(
		Function:Arc<
			dyn Fn(
					TCapability,
				) -> Pin<
					Box<dyn Future<Output = Result<TOutput, TError>> + Send>,

				> + Send
				+ Sync,

		>,
	) -> Self {
		Self { Function }
	}

	/// Applies the effect by executing its wrapped function with the provided
	/// capability. This is typically called by an `ApplicationRunTime`.
	///
	/// # Errors
	///
	/// Returns the effect's own `TError` from the wrapped closure.
	pub async fn Apply(
		&self,

		Capability:TCapability,
	) -> Result<TOutput, TError>
	where
		TCapability: Clone, {
		(self.Function)(Capability).await
	}

	/// Transforms the output of an effect from `TOutput` to `TNewOutput`.
	pub fn Map<TNewOutput, F>(
		self,

		_Function:F,
	) -> Struct<TCapability, TError, TNewOutput>
	where
		TCapability: 'static + Send,

		TError: 'static,

		TOutput: 'static + Send,

		TNewOutput: 'static,

		F: Fn(TOutput) -> TNewOutput + Send + Sync + 'static + Copy, {
		Struct::New(Arc::new(move |Capability| {
			let Function = self.Function.clone();

			Box::pin(async move {
				let Result = (Function)(Capability).await?;

				Ok(_Function(Result))
			})
		}))
	}
}

impl<TCapability, TError, TOutput> Clone
	for Struct<TCapability, TError, TOutput>
{

	/// Clones the action. This is a cheap operation as it only clones the
	/// `Arc` pointer to the underlying function.
	fn clone(&self) -> Self { Struct { Function:Arc::clone(&self.Function) } }
}
