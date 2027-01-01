//! # Telemetry::EmitOTLPSpan: the raw HTTP OTLP exporter
//!
//! ## Contract
//!
//! - Schema index: declares the `EmitOTLPSpan` relation and its `Available`,
//!   `Endpoint`, `Now`, `Rand`, `Send`, `Span` and `TraceID` children only.
//! - `MUST NOT` define items here; each child owns its part of the exporter and
//!   its refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Span::Fn` owns emission and the
//!   OTLP gate, `Send::Fn` the shared breaker-gated delegate used by both
//!   `Span::Fn` and `Telemetry::Delivery`, `Endpoint::Parse::Fn` the endpoint
//!   split, `TraceID::Fn` and `Rand::Fn` the identifiers, `Now::Fn` the clock.
//! - `Send::Fn` delegates emission to
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn`; it reads the
//!   `Available` breaker flag before delegating, while `Endpoint` is not on the
//!   current emit path.

/// The circuit-breaker flag for the OTLP pipe.
pub mod Available;

/// Split a collector endpoint into host:port and path.
pub mod Endpoint;

/// The wall-clock nanosecond timestamp.
pub mod Now;

/// A per-span random identifier.
pub mod Rand;

/// The shared breaker-gated span emission delegate.
pub mod Send;

/// Emit one span.
pub mod Span;

/// The process-wide trace ID.
pub mod TraceID;
