//! # Transport: the transport-layer abstraction
//!
//! ## Contract
//!
//! - Declares the transport-layer children behind `Strategy::ContractStrategy`, covering
//!   request/response/error types, configuration, context, selector,
//!   environment, type detection, correlation, retry, circuit breaker, registry
//!   and the typed manifest (`Manifest`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.
//!
//! Schema index: `Transport` declares the `Transport` namespace and its
//! children.

/// transport error, request, response, config, context and type values
pub mod Message;

/// transport strategy, retry, circuit-breaker and manifest contracts
pub mod Contract;

/// transport selector, environment and registry
pub mod Selection;

/// request correlation and timestamp helpers
pub mod Time;

/// the one authored transport envelope, framing, correlation, cancellation,
/// error, backpressure and coalescing policy
pub mod Policy;

pub use Message::{Config, Context, Error, Request, Response, Type};

pub use Contract::{CircuitBreaker, Manifest, Retry, Strategy};

pub use Selection::{Environment, Registry, Selector};

pub use Time::{Correlation, Timestamp};
