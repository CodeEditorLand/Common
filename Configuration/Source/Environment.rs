//! # Environment: the capability-providing contract
//!
//! Defines the core marker trait that serves as the foundation of the
//! application's dependency injection and capability system, beside its two
//! relations: `Has` (access to an environment) and `Requires` (a capability an
//! environment must provide).
//!
//! Exports: `Trait`.

use std::sync::Arc;

/// A marker trait for any struct that represents an application's environment.
///
/// An environment is a container that holds all the concrete service
/// implementations and application state necessary for executing actions. By
/// requiring that all environments implement this trait, the system can be
/// generic over any valid environment context.
///
/// The `Send + Sync + 'static` bounds are critical, ensuring that the
/// environment can be safely shared across asynchronous tasks and threads,
/// which is essential for a concurrent application.
pub trait Trait: Send + Sync + 'static {}

/// A blanket implementation that allows a shared, reference-counted pointer to
/// an environment (`Arc<TEnvironment>`) to also be treated as one.
///
/// This is a key ergonomic feature of the dependency injection system, enabling
/// shared state to be passed around and used seamlessly without needing to
/// constantly dereference `Arc` pointers.
impl<TEnvironment:Trait + ?Sized> Trait for Arc<TEnvironment> {}

/// The trait for any context-holding object that contains an environment.
pub mod Has;

/// The trait declaring which capability an environment must provide.
pub mod Requires;
