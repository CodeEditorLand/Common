//! # Telemetry::EmitOTLPSpan::Endpoint::Test::RefusesTLS: an https endpoint must not be read as plaintext

/// An `https://` endpoint must not be read as plaintext: the exporter has no
/// TLS, and connecting to port 443 in the clear is a silent downgrade.
#[test]
fn Fn() {

	assert!(Parse("https://collector.example/v1/traces").is_err());

	assert!(Parse("https://127.0.0.1:4318").is_err());
}

use super::super::Parse::Fn as Parse;
