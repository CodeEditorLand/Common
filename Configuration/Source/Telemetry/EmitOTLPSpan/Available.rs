//! # Telemetry::EmitOTLPSpan::Available: the circuit breaker
//!
//! ## What this is
//!
//! A crate-visible flag recording whether the OTLP pipe is still considered
//! reachable. It starts open; a single failed POST closes it, so a missing
//! collector does not tax every emit.
//!
//! ## What it refuses
//!
//! - A closed pipe: once the flag is false, emits are skipped rather than
//!   retried against a collector that already failed.

use std::sync::atomic::AtomicBool;

/// Whether the OTLP pipe is still considered reachable.
pub(crate) static Static:AtomicBool = AtomicBool::new(true);
