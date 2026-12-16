//! # Telemetry::EmitOTLPSpan: the raw HTTP OTLP exporter
//!
//! Fire-and-forget. Lifted from Mountain's `IPC/DevLog/EmitOTLPSpan` so Air /
//! Echo / Rest / Grove / Mist / SideCar all share the same raw HTTP path. A
//! single failed POST flips the availability flag to false so a missing
//! collector doesn't tax every emit. Release builds compile out via
//! `cfg!(debug_assertions)`.
//!
//! Schema index: `EmitOTLPSpan` declares the `EmitOTLPSpan` relation and its
//! children.

/// The circuit breaker: one failed POST disables the pipe.
pub mod Available;

/// Split a collector endpoint into host:port and path.
pub mod Endpoint;

/// The wall-clock nanosecond timestamp.
pub mod Now;

/// A per-span random identifier.
pub mod Rand;

/// Emit one span.
pub mod Span;

/// The process-wide trace ID.
pub mod TraceID;
