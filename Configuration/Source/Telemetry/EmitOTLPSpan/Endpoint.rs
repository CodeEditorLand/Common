//! # Telemetry::EmitOTLPSpan::Endpoint: split a collector endpoint
//!
//! ## What this is
//!
//! Splits a collector URL into `host:port`, request path (default
//! `/v1/traces`) and scheme, treating a bare host as plaintext to match the
//! `http://127.0.0.1:4318` default.
//!
//! ## What it refuses
//!
//! - A TLS endpoint. The exporter opens a plain `TcpStream`, so an `https://`
//!   collector would receive an unencrypted request on port 443. Stripping the
//!   scheme and connecting anyway is a silent downgrade; the endpoint is
//!   refused instead, and the caller disables the pipe.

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

	Ok(Struct { HostPort, Path, Scheme:Scheme::Plaintext })
}

#[cfg(test)]
mod Test {

	use super::{Fn, Scheme};

	#[test]
	fn SplitsHostAndDefaultPath() {
		let Parsed = Fn("http://127.0.0.1:4318").expect("plaintext endpoint");

		assert_eq!(Parsed.HostPort, "127.0.0.1:4318");

		assert_eq!(Parsed.Path, "/v1/traces");

		assert_eq!(Parsed.Scheme, Scheme::Plaintext);
	}

	#[test]
	fn KeepsAnExplicitPath() {
		let Parsed = Fn("http://collector:4318/v1/traces").expect("endpoint");

		assert_eq!(Parsed.HostPort, "collector:4318");

		assert_eq!(Parsed.Path, "/v1/traces");
	}

	#[test]
	fn TreatsABareHostAsPlaintext() {
		let Parsed = Fn("127.0.0.1:4318").expect("endpoint");

		assert_eq!(Parsed.HostPort, "127.0.0.1:4318");

		assert_eq!(Parsed.Scheme, Scheme::Plaintext);
	}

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
