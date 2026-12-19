//! # Environment::Requires: a capability an environment provides
//!
//! ## Contract
//!
//! - `Trait<Capability: ?Sized>: Environment::Trait` declares `Require(&self)
//!   -> Arc<Capability>`.
//! - `MUST` return a shared `Arc<Capability>`; `Require` is infallible
//!   (mechanism: return type).
//! - Refuses an environment without the capability: the bound `Self:
//!   Requires::Trait<Capability>` must hold (mechanism: trait bound).
//! - Blanket `impl<TEnvironment: Trait<Capability> + ?Sized, Capability:
//!   ?Sized> Trait<Capability> for Arc<TEnvironment>` delegates to
//!   `(**self).Require()` (mechanism: impl).
//!
//! ## Limits
//!
//! - Nothing at this level: `Require` is infallible and does not report a
//!   missing capability at runtime; the bound enforces it at compile time.

use std::sync::Arc;

use super::Trait as EnvironmentTrait;

/// A trait that enables an environment (`Self`) to provide a specific
/// capability (`Capability`).
///
/// This is the central mechanism for dependency injection. An action can be
/// generic over an environment `TEnvironment` as long as it has the bound
/// `TEnvironment: Requires::Trait<MyCapability>`. The effect can then call
/// `Require()` on the environment to receive a shared instance of the service
/// it needs to perform its operation. The `Capability` is typically a trait
/// object, such as `dyn FileSystem::Reader::Trait`.
pub trait Trait<Capability:?Sized>: EnvironmentTrait {
	/// Returns the required capability from the environment, wrapped in an
	/// `Arc` for safe, shared ownership.
	fn Require(&self) -> Arc<Capability>;
}

/// A blanket implementation that allows an `Arc<TEnvironment>` to provide a
/// capability if the inner environment `TEnvironment` can provide it.
///
/// This is a crucial piece of ergonomics that allows code to call `.Require()`
/// directly on a shared `Arc<TEnvironment>` reference without needing to
/// dereference it first, simplifying effect implementation logic.
impl<TEnvironment:Trait<Capability> + ?Sized, Capability:?Sized>
	Trait<Capability> for Arc<TEnvironment>
{
	/// Fulfills the requirement by dereferencing the `Arc` and calling the
	/// `Require` method on the inner environment `TEnvironment`.
	fn Require(&self) -> Arc<Capability> { (**self).Require() }
}
