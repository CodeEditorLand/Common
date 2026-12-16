//! # Effect::Action::Once: an operation that runs exactly once
//!
//! ## What this is
//!
//! The one-shot sibling of `Action::Struct`. It owns its captured arguments,
//! consumes itself on execution and cannot be cloned or replayed.
//!
//! ## Why it exists
//!
//! `Action::Struct` wraps a reusable `Fn`, so every invocation clones its
//! captured arguments. `WriteFileBytes` clones the whole `Vec<u8>` on each
//! `Apply`, which is correct for a replayable action and wasteful for a
//! request that will be executed once. This type carries the same operation
//! without the clone.
//!
//! ## What it refuses
//!
//! - A second execution: `Execute` takes `self` by value, so the type system
//!   rejects a replay.
//! - A shared closure: the factory is `FnOnce`, so a captured buffer is moved
//!   into the operation rather than cloned into it.
//!
//! Single execution is not idempotence: a retry after an uncertain commit is
//! still a separate decision (see `Transport::Retry::Decision`).
//!
//! Exports: `Struct`.

use std::{future::Future, pin::Pin};

/// A one-shot asynchronous operation.
pub struct Struct<TCapability, TError, TOutput> {
	/// The wrapped function. `None` only after `Execute` has taken it.
	Function: Option<
		Box<
			dyn FnOnce(
					TCapability,
				) -> Pin<
					Box<dyn Future<Output = Result<TOutput, TError>> + Send>,
				> + Send,
		>,
	>,
}

impl<TCapability, TError, TOutput> Struct<TCapability, TError, TOutput> {
	/// Creates a one-shot action from a function that consumes its arguments.
	pub fn New(
		Function:Box<
			dyn FnOnce(
					TCapability,
				) -> Pin<
					Box<dyn Future<Output = Result<TOutput, TError>> + Send>,
				> + Send,
		>,
	) -> Self {
		Self { Function:Some(Function) }
	}

	/// Executes the action with the provided capability, consuming it.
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

#[cfg(test)]
mod Tests {

	use std::sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	};

	use super::Struct;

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

	/// The captured payload is moved into the operation, not cloned: the drop
	/// counter reaches zero exactly once, after execution.
	#[test]
	fn ConsumesItsPayload() {
		let Drops = Arc::new(AtomicUsize::new(0));

		struct Payload(Arc<AtomicUsize>);

		impl Drop for Payload {
			fn drop(&mut self) { self.0.fetch_add(1, Ordering::SeqCst); }
		}

		let Owned = Payload(Arc::clone(&Drops));

		let Action = Struct::<(), String, usize>::New(Box::new(move |_| {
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
