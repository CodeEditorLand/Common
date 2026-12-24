//! # Effect::Action::Once::Execute: executes the action with the provided capability, consuming it

impl<TCapability, TError, TOutput> super::Struct<TCapability, TError, TOutput> {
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
		self.Function
			.take()
			.expect("a one-shot action executes exactly once")(
			Capability
		)
		.await
	}
}
