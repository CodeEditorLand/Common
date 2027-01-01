//! # Effect::Action::Apply: applies the effect by executing its wrapped function with the capability

impl<TCapability, TError, TOutput>
	super::EffectActionRow<TCapability, TError, TOutput>
{
	/// Applies the effect by executing its wrapped function with the provided
	/// capability. This is typically called by an `ApplicationRunTime`.
	///
	/// # Errors
	///
	/// Returns the effect's own `TError` from the wrapped closure.
	pub async fn Apply(
		&self,

		Capability: TCapability,
	) -> Result<TOutput, TError>
	where
		TCapability: Clone, {
		(self.Function)(Capability).await
	}
}
