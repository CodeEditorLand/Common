//! # Effect::RunTime: the effect-executing contract
//!
//! Defines the contract for any "engine" capable of executing actions: it
//! holds an environment, acquires the capability an action needs from it, and
//! runs the action.
//!
//! Exports: `Trait`.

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
