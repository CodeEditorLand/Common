//! # Telemetry::EmitOTLPSpan::Endpoint::Test::KeepsAnExplicitPath: an explicit path is kept beside the host

/// An explicit `/v1/traces` path is kept beside the host.
#[test]
fn Fn() {

	let Parsed = Parse("http://collector:4318/v1/traces").expect("endpoint");

	assert_eq!(Parsed.HostPort, "collector:4318");

	assert_eq!(Parsed.Path, "/v1/traces");
}

use super::super::Parse::Fn as Parse;
