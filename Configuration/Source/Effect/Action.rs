//! # Effect::Action: an asynchronous operation as a value
//!
//! ## What this is
//!
//! The core effect value: an `Arc`-shared closure that takes its required
//! capability and returns a pinned `Future<Output = Result<TOutput, TError>>`,
//! separating an operation's definition from its execution (`New`, `Apply`),
//! plus the `Once` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: `Apply` returns the effect's own error; the
//!   capability type fixes what the effect may touch.

use std::{future::Future, pin::Pin, sync::Arc};

/// A one-shot action that consumes its arguments and cannot be replayed.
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
///   FileSystemReader>`) that the effect's closure requires to run.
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
