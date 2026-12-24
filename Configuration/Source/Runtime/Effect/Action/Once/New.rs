//! # Effect::Action::Once::New: creates a one-shot action from a function that consumes its arguments

use std::{future::Future, pin::Pin};

impl<TCapability, TError, TOutput> super::Struct<TCapability, TError, TOutput> {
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
}
