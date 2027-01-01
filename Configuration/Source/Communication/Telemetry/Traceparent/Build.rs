//! # Telemetry::Traceparent::Build: build an outgoing header
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns `00-<trace_id>-<span_id>-01` from the process
//!   trace ID (`TraceID::Fn`), a fresh 64-bit span ID, `Version::Const` and
//!   `Sampled::Const`.
//! - `MUST NOT` emit an all-zero span ID (mechanism: `EmitOTLPSpan::Rand::Fn`
//!   loops until the random `u64` is nonzero).
//!
//! ## Limits
//!
//! - Span uniqueness across calls is probabilistic; no check rejects a repeated
//!   span ID.
//! - Trace ID stability is owned by `TraceID::Fn`.
//!
//! Implementation detail: `FreshSpanID::Fn` is a private helper used only by
//! `Fn`.

/// Formats a fresh nonzero span identifier as 16 lowercase hex digits for one
/// crossing.
mod FreshSpanID;

/// Builds a W3C `traceparent` header value for an outgoing crossing.
///
/// Same trace ID across the whole process; fresh span ID per call.
/// Example: `00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01`
pub fn Fn() -> String {

	format!(
		"{}-{}-{}-{}",

		Version::Const,

		TraceID::Fn(),

		FreshSpanID::Fn(),

		Sampled::Const
	)
}

/// Header build tests.
#[cfg(test)]
mod Test;

use crate::Telemetry::EmitOTLPSpan;

use super::{Sampled, TraceID, Version};
