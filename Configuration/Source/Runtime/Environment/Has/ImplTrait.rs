//! # Environment::Has::EnvironmentHas: Trait implementation

/// A blanket implementation for `Arc<T>`. This allows code to treat an
/// `Arc<TRunTime>` as if it were `TRunTime` for the purpose of getting the
/// environment. This is required by the blanket runtime impl for
/// `Arc<TRunTime>` which has a `where Self: Has` bound.
impl<T:EnvironmentHas> EnvironmentHas for Arc<T> {

	type EnvironmentType = T::EnvironmentType;

	/// Delegates to the inner value's `GetEnvironment`.
	fn GetEnvironment(&self) -> Arc<Self::EnvironmentType> {
		(**self).GetEnvironment()
	}
}

use std::sync::Arc;

use crate::Environment::RuntimeEnvironment as EnvironmentTrait;

use super::EnvironmentHas;
