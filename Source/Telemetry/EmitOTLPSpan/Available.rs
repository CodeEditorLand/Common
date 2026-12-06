//! # Telemetry::EmitOTLPSpan::Available: the circuit breaker
//!
//! Starts open. A single failed POST closes it, so a missing collector does not
//! tax every emit.
//!
//! Exports: `Static` (crate-visible).

use std::sync::atomic::AtomicBool;

/// Whether the OTLP pipe is still considered reachable.
pub(crate) static Static:AtomicBool = AtomicBool::new(true);
