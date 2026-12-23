//! # Transport: the transport-layer abstraction
//!
//! ## Contract
//!
//! - Declares the transport-layer children behind `Strategy::Trait`, covering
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

/// How a request is correlated with its response.
pub mod Correlation;

/// Timestamp helpers for transport records.
pub mod Timestamp;

/// The transport strategy contract and its implementations.
pub mod Strategy;

/// Circuit breaker: fault tolerance for one transport.
pub mod CircuitBreaker;

/// Retry strategy and its timings.
pub mod Retry;

/// The transport error type.
pub mod Error;

/// The transport request type.
pub mod Request;

/// The transport response type.
pub mod Response;

/// Transport configuration and its builders.
pub mod Config;

/// One selection's inputs.
pub mod Context;

/// How a transport is chosen from the registered ones.
pub mod Selector;

/// What the host can do, and what a selection requires.
pub mod Environment;

/// Which mechanism carries the message, and how it is detected.
pub mod Type;

/// The registry of transport implementations.
pub mod Registry;

/// The typed transport manifest: entry and channel rows, validation and
/// lookup.
pub mod Manifest;
