//! # Environment::Requires: a capability an environment provides
//!
//! ## Contract
//!
//! - `Trait<Capability: ?Sized>: Environment::RuntimeEnvironment` declares
//!   `Require(&self) -> Arc<Capability>`.
//! - `MUST` return a shared `Arc<Capability>`; `Require` is infallible
//!   (mechanism: return type).
//! - Refuses an environment without the capability: the bound `Self:
//!   Requires::EnvironmentRequires<Capability>` must hold (mechanism: trait
//!   bound).
//! - `EnvironmentRequires` provides `Require_FromArc(&Arc<Self>) ->
//!   Arc<Capability>`, defaulting to `Require` on the inner value; an
//!   environment that is always held behind an `Arc` overrides it to clone the
//!   handle instead of allocating a new one (mechanism: provided method).
//! - Blanket `impl<TEnvironment: Trait<Capability> + ?Sized, Capability:
//!   ?Sized> Trait<Capability> for Arc<TEnvironment>` delegates to
//!   `TEnvironment::Require_FromArc(self)` (mechanism: impl).
//!
//! ## Limits
//!
//! - Nothing at this level: `Require` is infallible and does not report a
//!   missing capability at runtime; the bound enforces it at compile time.

/// A trait that enables an environment (`Self`) to provide a specific
/// capability (`Capability`).
///
/// This is the central mechanism for dependency injection. An action can be
/// generic over an environment `TEnvironment` as long as it has the bound
/// `TEnvironment: Requires::EnvironmentRequires<MyCapability>`. The effect can
/// then call `Require()` on the environment to receive a shared instance of the
/// service it needs to perform its operation. The `Capability` is typically a
/// trait object, such as `dyn FileSystem::Reader::ContractReader`.
pub trait EnvironmentRequires<Capability: ?Sized>: EnvironmentTrait {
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
	fn Require_FromArc(this: &Arc<Self>) -> Arc<Capability> {
		(**this).Require()
	}
}

mod ImplTrait;

use std::sync::Arc;

use crate::Environment::RuntimeEnvironment as EnvironmentTrait;
