//! # Effect::RunTime: the effect-executing contract
//!
//! ## Contract
//!
//! - `Trait: Has::EnvironmentHas + Send + Sync + 'static` declares
//!   `Run<TCapabilityProvider, TError, TOutput>(&self, Effect:
//!   Action::EffectActionRow<Arc<TCapabilityProvider>, TError, TOutput>) ->
//!   Result<TOutput, TError>` with the
//!   `Requires::EnvironmentRequires<TCapabilityProvider>` bound on
//!   `Self::EnvironmentType`.
//! - `MUST` obtain the capability from its environment before invoking the
//!   effect: `Self::EnvironmentType:
//!   Requires::EnvironmentRequires<TCapabilityProvider>` is a bound on `Run`
//!   (mechanism: type).
//! - Blanket `impl<TRunTime: Trait> Trait for Arc<TRunTime>` delegates `Run` to
//!   `(**self).Run(Effect)` (mechanism: impl).
//!
//! ## Limits
//!
//! - Does not prescribe how the capability is acquired or scheduled, or how
//!   `TError` is converted; implementations own them.
//! - Does not report a missing capability at runtime: the bound rejects an
//!   environment without it at compile time.

/// The core trait for any runtime capable of executing actions.
#[async_trait]
pub trait EffectRunTime: Has::EnvironmentHas + Send + Sync + 'static {
	/// Executes an effect using the environment provided by the runtime.
	///
	/// The runtime is responsible for acquiring the necessary capability from
	/// its environment and passing it to the effect's execution logic.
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
		TOutput: Send + Sync + 'static;
}

mod ImplTrait;

use std::sync::Arc;

use async_trait::async_trait;

use crate::{
	Effect::Action,
	Environment::{Has, Requires},
	Error::Common,
};
