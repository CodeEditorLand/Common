//! # Effect::Action::Map: transforms the output of an effect from TOutput to TNewOutput

impl<TCapability, TError, TOutput> super::EffectActionRow<TCapability, TError, TOutput> {

	/// Transforms the output of an effect from `TOutput` to `TNewOutput`.
	pub fn Map<TNewOutput, F>(
		self,

		_Function:F,
	) -> super::EffectActionRow<TCapability, TError, TNewOutput>
	where
		TCapability: 'static + Send,

		TError: 'static,

		TOutput: 'static + Send,

		TNewOutput: 'static,

		F: Fn(TOutput) -> TNewOutput + Send + Sync + 'static + Copy, {
		super::EffectActionRow::New(Arc::new(move |Capability| {
			let Function = self.Function.clone();

			Box::pin(
				async move { Ok(_Function((Function)(Capability).await?)) },
			)
		}))
	}
}

use std::sync::Arc;
