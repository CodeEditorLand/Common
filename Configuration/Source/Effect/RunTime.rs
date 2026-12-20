//! # Effect::RunTime: the effect-executing contract
//!
//! ## Contract
//!
//! - `Trait: Has::Trait + Send + Sync + 'static` declares
//!   `Run<TCapabilityProvider, TError, TOutput>(&self, Effect:
//!   Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>) ->
//!   Result<TOutput, TError>` with the `Requires::Trait<TCapabilityProvider>`
//!   bound on `Self::EnvironmentType`.
//! - `MUST` obtain the capability from its environment before invoking the
//!   effect: `Self::EnvironmentType: Requires::Trait<TCapabilityProvider>` is a
//!   bound on `Run` (mechanism: type).
//! - Blanket `impl<TRunTime: Trait> Trait for Arc<TRunTime>` delegates `Run` to
//!   `(**self).Run(Effect)` (mechanism: impl).
//!
//! ## Limits
//!
//! - Does not prescribe how the capability is acquired or scheduled, or how
//!   `TError` is converted; implementations own them.
//! - Does not report a missing capability at runtime: the bound rejects an
//!   environment without it at compile time.

use std::sync::Arc;

use async_trait::async_trait;

use super::Action;

use crate::{
	Environment::{Has, Requires},
	Error::Common,
};

/// The core trait for any runtime capable of executing actions.
#[async_trait]
pub trait Trait: Has::Trait + Send + Sync + 'static {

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

		Effect:Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,

		Self::EnvironmentType: Requires::Trait<TCapabilityProvider>,

		TError: From<Common::Enum> + Send + Sync + 'static,

		TOutput: Send + Sync + 'static;
}

/// A blanket implementation that allows a shared `Arc` of a runtime to also be
/// used as a runtime.
#[async_trait]
impl<TRunTime:Trait> Trait for Arc<TRunTime> {

	/// Delegates to the wrapped runtime's `Run`.
	///
	/// # Errors
	///
	/// Returns the effect's own `TError`.
	async fn Run<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect:Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,

		Self::EnvironmentType: Requires::Trait<TCapabilityProvider>,

		TError: From<Common::Enum> + Send + Sync + 'static,

		TOutput: Send + Sync + 'static, {
		(**self).Run(Effect).await
	}
}
