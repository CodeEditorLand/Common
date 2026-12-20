//! # Telemetry::EmitOTLPSpan::Endpoint: split a collector endpoint
//!
//! ## Contract
//!
//! - `Fn(Endpoint) -> Result<Struct, &'static str>`: splits a collector URL
//!   into `HostPort`, `Path` and `Scheme`.
//! - `MUST` return `Scheme::Plaintext` for a bare host (no scheme) and for an `http://`
//!   endpoint (mechanism: `strip_prefix("http://")` falls back to the whole
//!   string).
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
//!   handling to `Console::Telemetry::Span_Gated`, so nothing in this crate
//!   calls `Fn`.

/// The transport the endpoint names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {

	/// A plaintext `http://` endpoint, which the raw exporter can speak.
	Plaintext,
}

/// A parsed collector endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// `host:port`.
	pub HostPort:String,

	/// The request path, defaulting to `/v1/traces`.
	pub Path:String,

	/// The scheme the endpoint may speak.
	pub Scheme:Scheme,
}

/// Split a collector endpoint into its host, path and scheme.
///
/// A bare host (no scheme) is treated as plaintext, matching the existing
/// configuration default of `http://127.0.0.1:4318`.
///
/// # Errors
///
/// Returns `Err` with a static message when `Endpoint` starts with
/// `https://`, because the raw exporter has no TLS.
pub(crate) fn Fn(Endpoint:&str) -> Result<Struct, &'static str> {

	let WithoutScheme = match Endpoint.strip_prefix("https://") {
		Some(_) => {
			return Err("an https collector endpoint needs TLS, which the \
			            raw exporter does not provide");
		},

		None => Endpoint.strip_prefix("http://").unwrap_or(Endpoint),
	};

	let (HostPort, Path) = match WithoutScheme.split_once('/') {
		Some((HP, Rest)) => {
			(HP.to_string(), format!("/{}", Rest.trim_start_matches('/')))
		},

		None => (WithoutScheme.to_string(), "/v1/traces".to_string()),
	};

	let Path = match Path.as_str() {
		"/" => "/v1/traces".to_string(),

		_ => Path,
	};

	// Validate the host and port: an empty host, a missing port or a port
	// outside 1..=65535 is refused before any socket is opened.
	let (Host, Port) = match HostPort.rsplit_once(':') {
		Some((Host, Port)) => (Host, Port),

		None => (HostPort.as_str(), ""),
	};

	if Host.is_empty() || Host == "[]" {
		return Err("collector endpoint needs a host");
	}

	if Port.is_empty() {
		return Err("collector endpoint needs a port (host:port)");
	}

	match Port.parse::<u16>() {
		Ok(Value) if Value > 0 => {},

		_ => return Err("collector endpoint port must be 1-65535"),
	}

	Ok(Struct { HostPort, Path, Scheme:Scheme::Plaintext })
}

/// Proves the splitter keeps the host and path, defaults the path to
/// `/v1/traces`, treats a bare host as plaintext and refuses `https://`.
#[cfg(test)]
mod Test {
	use super::{Fn, Scheme};

	/// `http://127.0.0.1:4318` yields host `127.0.0.1:4318`, path
	/// `/v1/traces` and `Plaintext`.
	#[test]
	fn SplitsHostAndDefaultPath() {
		let Parsed = Fn("http://127.0.0.1:4318").expect("plaintext endpoint");

		assert_eq!(Parsed.HostPort, "127.0.0.1:4318");

		assert_eq!(Parsed.Path, "/v1/traces");

		assert_eq!(Parsed.Scheme, Scheme::Plaintext);
	}

	/// An explicit `/v1/traces` path is kept beside the host.
	#[test]
	fn KeepsAnExplicitPath() {
		let Parsed = Fn("http://collector:4318/v1/traces").expect("endpoint");

		assert_eq!(Parsed.HostPort, "collector:4318");

		assert_eq!(Parsed.Path, "/v1/traces");
	}

	/// A bare `host:port` with no scheme yields `Plaintext`.
	#[test]
	fn TreatsABareHostAsPlaintext() {
		let Parsed = Fn("127.0.0.1:4318").expect("endpoint");

		assert_eq!(Parsed.HostPort, "127.0.0.1:4318");

		assert_eq!(Parsed.Scheme, Scheme::Plaintext);
	}

	/// A trailing `/` path becomes `/v1/traces`.
	#[test]
	fn TrailingSlashUsesTheDefaultPath() {
		let Parsed = Fn("http://collector:4318/").expect("endpoint");

		assert_eq!(Parsed.Path, "/v1/traces");
	}

	/// An `https://` endpoint must not be read as plaintext: the exporter has no
	/// TLS, and connecting to port 443 in the clear is a silent downgrade.
	#[test]
	fn RefusesTLS() {
		assert!(Fn("https://collector.example/v1/traces").is_err());

		assert!(Fn("https://127.0.0.1:4318").is_err());
	}
}
