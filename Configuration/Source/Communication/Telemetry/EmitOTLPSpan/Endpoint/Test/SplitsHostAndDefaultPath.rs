//! # Telemetry::EmitOTLPSpan::Endpoint::Test::SplitsHostAndDefaultPath: http endpoint yields host, default path and Plaintext

use super::super::Parse::Fn as Parse;
use super::super::Scheme::Enum as Scheme;

/// `http://127.0.0.1:4318` yields host `127.0.0.1:4318`, path
/// `/v1/traces` and `Plaintext`.
#[test]
fn Fn() {
	let Parsed = Parse("http://127.0.0.1:4318").expect("plaintext endpoint");

	assert_eq!(Parsed.HostPort, "127.0.0.1:4318");

	assert_eq!(Parsed.Path, "/v1/traces");

	assert_eq!(Parsed.Scheme, Scheme::Plaintext);
}
