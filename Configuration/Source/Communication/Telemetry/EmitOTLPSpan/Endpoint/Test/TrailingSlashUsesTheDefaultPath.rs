//! # Telemetry::EmitOTLPSpan::Endpoint::Test::TrailingSlashUsesTheDefaultPath: a trailing slash becomes /v1/traces

/// A trailing `/` path becomes `/v1/traces`.
#[test]
fn Fn() {

	assert_eq!(
		Parse("http://collector:4318/").expect("endpoint").Path,

		"/v1/traces"
	);
}

use super::super::Parse::Fn as Parse;
