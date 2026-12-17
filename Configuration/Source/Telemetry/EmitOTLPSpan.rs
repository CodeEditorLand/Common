//! # Telemetry::EmitOTLPSpan: the raw HTTP OTLP exporter
//!
//! ## What this is
//!
//! The fire-and-forget raw HTTP OTLP span exporter shared by Air, Echo, Rest,
//! Grove, Mist and SideCar (lifted from Mountain's `IPC/DevLog/EmitOTLPSpan`):
//! circuit breaker, endpoint split, wall-clock `Now`, random `Rand`, `Span`
//! emission and the process-wide `TraceID`.
//!
//! ## What it refuses
//!
//! - A missing collector: one failed POST flips `Available` to false so later
//!   emits are skipped; release builds compile the pipe out via
//!   `cfg!(debug_assertions)`.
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
