//! # Effect::Execute: run an effect against a runtime
//!
//! ## Contract
//!
//! - `Fn<TRunTime, TCapabilityProvider, TError, TOutput>(RunTime:
//!   Arc<TRunTime>, Effect: Action::EffectActionRow<Arc<TCapabilityProvider>,
//!   TError, TOutput>) -> Result<TOutput, TError>`: delegates to
//!   `RunTime::EffectRunTime::Run(Effect)`.
//! - `MUST` delegate unchanged: the body awaits `RunTime.Run(Effect)` once
//!   (mechanism: single call).
//! - Refuses an environment that does not provide the capability:
//!   `TRunTime::EnvironmentType:
//!   Requires::EnvironmentRequires<TCapabilityProvider>` must hold (mechanism:
//!   trait bound).
//!
//! ## Limits
//!
//! - Does not retry, wrap or convert the effect's error beyond the `TError:
//!   From<Common::Enum>` bound; `RunTime::EffectRunTime` owns execution.
//! - Does not acquire the capability itself: the runtime owns the environment.

/// A generic effect execution helper that takes a runtime and an effect, and
/// executes the effect using that runtime.
///
/// Provides a more concise and declarative syntax for running effects,
/// abstracting away the direct `RunTime.Run(Effect)` call and making the intent
/// of the code clearer.
///
/// # Errors
///
/// Returns the effect's own `TError`; `TError: From<Common::Enum>` is required
/// by the bound.
pub async fn Fn<TRunTime, TCapabilityProvider, TError, TOutput>(
	RunTime: Arc<TRunTime>,

	Effect: Action::EffectActionRow<Arc<TCapabilityProvider>, TError, TOutput>,
) -> Result<TOutput, TError>
where
	TRunTime: RunTime::EffectRunTime,
	TCapabilityProvider: ?Sized + Send + Sync + 'static,
	TRunTime::EnvironmentType:
		Requires::EnvironmentRequires<TCapabilityProvider>,
	TError: From<Common::ErrorCommon> + Send + Sync + 'static,
	TOutput: Send + Sync + 'static, {
	RunTime.Run(Effect).await
}

use std::sync::Arc;

use super::{Action, RunTime};
use crate::{Environment::Requires, Error::Common};
