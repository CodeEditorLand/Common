//! # Environment: the capability-providing contract
//!
//! ## Contract
//!
//! - `Trait: Send + Sync + 'static` is the empty marker for an application
//!   environment, with a blanket `impl<TEnvironment: Trait + ?Sized> Trait for
//!   Arc<TEnvironment>`.
//! - Declares `Has`, `Requires`, `Keys` and `Values`.
//! - `Keys` is the one owner of the environment-key vocabulary every Element
//!   reads.
//! - `Values` is the `env` namespace contract: identity, app metadata,
//!   clipboard, shell, telemetry state, UI kind, log level and external URI
//!   operations.
//! - `MUST NOT` add methods to the marker: `Trait` is empty (mechanism: empty
//!   trait body); `Has` and `Requires` own access and capability obligations.
//!
//! ## Limits
//!
//! - Nothing at this level: empty marker trait; `Has` and `Requires` own access
//!   and capability obligations, `Keys` owns the key vocabulary and `Values`
//!   owns the `env` namespace contract.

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

/// The shared environment-key vocabulary (`Caller`, `Shell`, `Build`,
/// `PlistSkip`).
pub mod Keys;

/// The `env` namespace contract (`machineId`, `sessionId`, app metadata,
/// clipboard, shell, telemetry, log level, external URI operations).
pub mod Values;
