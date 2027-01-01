//! # Telemetry::EmitOTLPSpan::Endpoint: split a collector endpoint
//!
//! ## Contract
//!
//! - `Parse::Fn(Endpoint) -> Result<Struct, &'static str>`: splits a collector
//!   URL into `HostPort`, `Path` and `Scheme`.
//! - `MUST` return `Scheme::EndpointSchemeEnum::Plaintext` for a bare host (no scheme) and
//!   for an `http://` endpoint (mechanism: `strip_prefix("http://")` falls
//!   back to the whole string).
//! - `MUST` default the path to `/v1/traces` when the endpoint carries no path
//!   or only `/` (mechanism: the `match` on the split result and on `"/"`).
//! - Refuses an `https://` endpoint with an `Err` (mechanism: `Result`): the
//!   exporter opens a plain `TcpStream` and would send the request in cleartext
//!   to port 443.
//! - Refuses an empty host, a missing port or a port outside `1..=65535`
//!   (mechanism: `Result` with a static message).
//!
//! ## Limits
//!
//! - Does not resolve the host (no DNS lookup); validates only that the host is
//!   non-empty and that the port parses to `1..=65535`.
//! - Does not handle a missing collector: `Span::Fn` delegates endpoint
//!   handling to `Console::Telemetry::Emit::Traces::Span_Gated::Fn`, so nothing
//!   in this crate calls `Parse::Fn`.

/// The transport the endpoint names.
pub mod Scheme;

/// Split a collector endpoint into its host, path and scheme.
mod Parse;

/// A parsed collector endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmitOTLPSpanEndpoint {
	/// `host:port`.
	pub HostPort: String,

	/// The request path, defaulting to `/v1/traces`.
	pub Path: String,

	/// The scheme the endpoint may speak.
	pub Scheme: Scheme::EndpointSchemeEnum,
}

/// Proves the splitter keeps the host and path, defaults the path to
/// `/v1/traces`, treats a bare host as plaintext and refuses `https://`.
#[cfg(test)]
mod Test;
