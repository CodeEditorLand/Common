//! # Effect::RunTime::EffectRunTime: Trait implementation

/// A blanket implementation that allows a shared `Arc` of a runtime to also be
/// used as a runtime.
#[async_trait]
impl<TRunTime: EffectRunTime> EffectRunTime for Arc<TRunTime> {
	/// Delegates to the wrapped runtime's `Run`.
	///
	/// # Errors
	///
	/// Returns the effect's own `TError`.
	async fn Run<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect: Action::EffectActionRow<
			Arc<TCapabilityProvider>,
			TError,
			TOutput,
		>,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,
		Self::EnvironmentType:
			Requires::EnvironmentRequires<TCapabilityProvider>,
		TError: From<Common::ErrorCommon> + Send + Sync + 'static,
		TOutput: Send + Sync + 'static, {
		(**self).Run(Effect).await
	}
}

use std::sync::Arc;

use async_trait::async_trait;

use crate::{Effect::Action, Environment::Requires, Error::Common};
use super::EffectRunTime;
