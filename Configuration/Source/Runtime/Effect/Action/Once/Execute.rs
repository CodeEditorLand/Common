//! # Effect::Action::Once::Execute: executes the action with the provided capability, consuming it

impl<TCapability, TError, TOutput>
	super::ActionOnce<TCapability, TError, TOutput>
{
	/// Executes the action with the provided capability, consuming it.
	///
	/// # Errors
	///
	/// Returns the effect's own `TError` from the wrapped function.
	pub async fn Execute(
		self,

		Capability: TCapability,
	) -> Result<TOutput, TError> {
		(self.Function)(Capability).await
	}
}
