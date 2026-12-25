//! # Telemetry::EmitOTLPSpan::Available: the circuit breaker
//!
//! ## Contract
//!
//! - `Static`: a crate-visible `AtomicBool` holding whether the OTLP pipe is
//!   considered reachable; it starts `true` (mechanism: `AtomicBool::new`).
//!
//! ## Limits
//!
//! - Nothing in this crate reads or clears the flag: `Span::Fn` delegates to
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn`, so the breaker is not
//!   currently enforced by the exporter.
//! - Does not record why the pipe closed or when it would reopen.

/// Whether the OTLP pipe is still considered reachable.
pub(crate) static Static:AtomicBool = AtomicBool::new(true);

use std::sync::atomic::AtomicBool;
