//! # Environment::Requires::Require: Trait method

/// A blanket implementation that allows an `Arc<TEnvironment>` to provide a
/// capability if the inner environment `TEnvironment` can provide it.
///
/// This is a crucial piece of ergonomics that allows code to call `.Require()`
/// directly on a shared `Arc<TEnvironment>` reference without needing to
/// dereference it first, simplifying effect implementation logic.
impl<TEnvironment:EnvironmentRequires<Capability> + ?Sized, Capability:?Sized>
	EnvironmentRequires<Capability> for Arc<TEnvironment>
{

	/// Fulfills the requirement through the environment's
	/// `Require_FromArc` hook, which lets an `Arc`-backed environment reuse
	/// this same handle instead of allocating a fresh `Arc`.
	fn Require(&self) -> Arc<Capability> { TEnvironment::Require_FromArc(self) }
}

use std::sync::Arc;

use crate::Environment::RuntimeEnvironment as EnvironmentTrait;

use super::EnvironmentRequires;
