//! # Environment::Has: access to an environment
//!
//! ## What this is
//!
//! The trait for any context-holding object that exposes a shared
//! `Arc<Self::EnvironmentType>` through `GetEnvironment`, with a blanket impl
//! for `Arc<T>`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the trait has one infallible accessor; the runtime
//!   owns the environment it hands out.

use std::sync::Arc;

use super::Trait as EnvironmentTrait;

/// A generic trait for any type that holds a shared, reference-counted pointer
/// to an environment.
///
/// This is primarily implemented by the application runtime, which needs to
/// provide access to the environment it manages so that actions can be
/// executed with the correct context and capabilities.
pub trait Trait {
	/// The specific, concrete type of the environment this struct holds.
	type EnvironmentType: EnvironmentTrait;

	/// Gets a shared, reference-counted pointer to the environment.
	fn GetEnvironment(&self) -> Arc<Self::EnvironmentType>;
}

/// A blanket implementation for `Arc<T>`. This allows code to treat an
/// `Arc<TRunTime>` as if it were `TRunTime` for the purpose of getting the
/// environment. This is required by the blanket runtime impl for
/// `Arc<TRunTime>` which has a `where Self: Has` bound.
impl<T:Trait> Trait for Arc<T> {
	type EnvironmentType = T::EnvironmentType;

	fn GetEnvironment(&self) -> Arc<Self::EnvironmentType> {
		(**self).GetEnvironment()
	}
}
