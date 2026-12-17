//! # Effect::RunTime: the effect-executing contract
//!
//! ## What this is
//!
//! The contract for any engine that executes actions: it holds an environment
//! (`Has::Trait`), acquires the capability an action needs (`Requires::Trait`)
//! and runs the action; a blanket impl covers `Arc<TRunTime>`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the trait's `Run` returns the effect's own error;
//!   the bounds reject an environment lacking the capability.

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
