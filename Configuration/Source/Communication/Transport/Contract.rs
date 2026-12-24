//! # Transport::Contract: transport strategy, retry, circuit-breaker and manifest contracts

/// The transport strategy contract and its implementations.
pub mod Strategy;

/// Retry strategy and its timings.
pub mod Retry;

/// Circuit breaker: fault tolerance for one transport.
pub mod CircuitBreaker;

/// The typed transport manifest: entry and channel rows, validation and
/// lookup.
pub mod Manifest;
