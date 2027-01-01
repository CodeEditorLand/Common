//! # Effect::Action::New: creates a new action from a given function closure

impl<TCapability, TError, TOutput> super::EffectActionRow<TCapability, TError, TOutput> {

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
}

use std::{future::Future, pin::Pin, sync::Arc};
