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
//! - `Trait` provides `Require_FromArc(&Arc<Self>) -> Arc<Capability>`,
//!   defaulting to `Require` on the inner value; an environment that is always
//!   held behind an `Arc` overrides it to clone the handle instead of
//!   allocating a new one (mechanism: provided method).
//! - Blanket `impl<TEnvironment: Trait<Capability> + ?Sized, Capability:
//!   ?Sized> Trait<Capability> for Arc<TEnvironment>` delegates to
//!   `TEnvironment::Require_FromArc(self)` (mechanism: impl).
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

	/// Returns the required capability when the environment is held behind a
	/// shared `Arc<Self>`.
	///
	/// Defaults to `Require` on the inner value, which costs a clone when the
	/// environment is not itself the `Arc` payload. An environment that is
	/// always stored as `Arc<Self>` overrides this to clone the handle and
	/// coerce it to `Arc<Capability>`, avoiding the allocation on every call.
	fn Require_FromArc(this:&Arc<Self>) -> Arc<Capability> {
		(**this).Require()
	}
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

	/// Fulfills the requirement through the environment's
	/// `Require_FromArc` hook, which lets an `Arc`-backed environment reuse
	/// this same handle instead of allocating a fresh `Arc`.
	fn Require(&self) -> Arc<Capability> { TEnvironment::Require_FromArc(self) }
}
