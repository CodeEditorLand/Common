//! # Environment::ImplTrait: blanket `Trait` implementation for `Arc<TEnvironment>`

/// A blanket implementation that allows a shared, reference-counted pointer to
/// an environment (`Arc<TEnvironment>`) to also be treated as one.
///
/// This is a key ergonomic feature of the dependency injection system, enabling
/// shared state to be passed around and used seamlessly without needing to
/// constantly dereference `Arc` pointers.
impl<TEnvironment: RuntimeEnvironment + ?Sized> RuntimeEnvironment
	for Arc<TEnvironment>
{
}

use std::sync::Arc;

use super::RuntimeEnvironment;
