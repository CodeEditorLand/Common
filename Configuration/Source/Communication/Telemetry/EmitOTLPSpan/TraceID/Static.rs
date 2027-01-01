//! # Telemetry::EmitOTLPSpan::TraceID::Static: one-slot cache of the process trace ID

/// One-slot cache of the process trace ID, filled on the first `Fn` call.
pub(super) static Static: OnceLock<String> = OnceLock::new();

use std::sync::OnceLock;
