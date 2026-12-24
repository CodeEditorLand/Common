//! # Telemetry::EmitOTLPSpan::Endpoint::Test::TreatsABareHostAsPlaintext: a bare host with no scheme yields Plaintext

/// A bare `host:port` with no scheme yields `Plaintext`.
#[test]
fn Fn() {
	let Parsed = Parse("127.0.0.1:4318").expect("endpoint");

	assert_eq!(Parsed.HostPort, "127.0.0.1:4318");

	assert_eq!(Parsed.Scheme, Scheme::Plaintext);
}

use super::super::Parse::Fn as Parse;
use super::super::Scheme::Enum as Scheme;
