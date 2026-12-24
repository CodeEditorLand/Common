//! # Telemetry::Traceparent::Build::FreshSpanID: formats a fresh nonzero span identifier as 16 lowercase hex digits

/// Formats a fresh nonzero span identifier as 16 lowercase hex digits for one
/// crossing.
pub(super) fn Fn() -> String { format!("{:016x}", EmitOTLPSpan::Rand::Fn()) }

use crate::Telemetry::EmitOTLPSpan;
