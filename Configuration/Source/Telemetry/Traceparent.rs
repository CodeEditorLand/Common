//! # Telemetry::Traceparent: the W3C trace-context header
//!
//! Used by every emit / RPC site that crosses a tier boundary (Mountain → Sky
//! tauri events, Mountain → Cocoon gRPC, Sky → Mountain TauriInvoke, Cocoon →
//! Mountain gRPC). The format is the standard
//! `version-traceid-parentid-flags` from
//! <https://www.w3.org/TR/trace-context/>.
//!
//! Mountain (and every sidecar that imports `CommonLibrary::Telemetry`) reuses
//! one `OTLP_TRACE_ID` per process via `EmitOTLPSpan::TraceID::Fn`, so the
//! trace_id field of the header stays stable for the lifetime of the process.
//! Each emit mints a fresh `span_id` so the receiver can attach a child span
//! keyed on this exact crossing.
//!
//! Schema index: `Traceparent` declares the `Traceparent` relation and its
//! children.

/// Build a header for an outgoing crossing.
pub mod Build;

/// The decoded crossing-id pair.
pub mod Decoded;

/// Parse an incoming header.
pub mod Parse;

/// The sampled-flag spelling.
pub mod Sampled;

/// The trace ID this process reports.
pub mod TraceID;

/// The version-00 spelling.
pub mod Version;

/// Header round-trip and rejection tests.
#[cfg(test)]
pub mod Tests;
