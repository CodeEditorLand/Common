//! # Telemetry::EmitOTLPSpan::Available: the circuit breaker
//!
//! ## Contract
//!
//! - `Static`: a crate-visible `AtomicBool` holding whether the OTLP pipe is
//!   considered reachable; it starts `true` (mechanism: `AtomicBool::new`).
//!
//! ## Limits
//!
//! - `Send::Fn` reads the flag and refuses emission while it is `false`, but
//!   nothing in this crate clears it: `Send::Fn` delegates delivery to
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn`, so only the exporter
//!   that observes a failure can open the breaker.
//! - Does not record why the pipe closed or when it would reopen.

/// Whether the OTLP pipe is still considered reachable.
pub(crate) static Static: AtomicBool = AtomicBool::new(true);

use std::sync::atomic::AtomicBool;
