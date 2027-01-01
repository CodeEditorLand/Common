//! # Environment::Has: access to an environment
//!
//! ## Contract
//!
//! - `EnvironmentHas` declares `type EnvironmentType:
//!   Environment::RuntimeEnvironment` and `GetEnvironment(&self) ->
//!   Arc<Self::EnvironmentType>`.
//! - `MUST` expose the environment as a shared `Arc` (mechanism: return type).
//! - Blanket `impl<T: Trait> Trait for Arc<T>` delegates to
//!   `(**self).GetEnvironment()` (mechanism: impl).
//!
//! ## Limits
//!
//! - Nothing at this level: one infallible accessor; the runtime owns the
//!   environment it hands out.

/// A generic trait for any type that holds a shared, reference-counted pointer
/// to an environment.
///
/// This is primarily implemented by the application runtime, which needs to
/// provide access to the environment it manages so that actions can be
/// executed with the correct context and capabilities.
pub trait EnvironmentHas {
	/// The specific, concrete type of the environment this struct holds.
	type EnvironmentType: EnvironmentTrait;

	/// Gets a shared, reference-counted pointer to the environment.
	fn GetEnvironment(&self) -> Arc<Self::EnvironmentType>;
}

mod ImplTrait;

use std::sync::Arc;

use crate::Environment::RuntimeEnvironment as EnvironmentTrait;
