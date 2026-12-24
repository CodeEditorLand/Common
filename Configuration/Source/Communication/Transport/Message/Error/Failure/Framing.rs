//! # Transport::Error::Failure::Framing: framing and circuit-breaker failure constructors

/// Builds a `SerializationError` error.
pub mod Serialization;

/// Builds a `MessageTooLarge` error.
pub mod MessageTooLarge;

/// Builds a `CircuitBreakerOpen` error.
pub mod CircuitBreakerOpen;
