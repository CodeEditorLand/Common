//! # Telemetry::EmitOTLPSpan::Endpoint: split a collector endpoint
//!
//! The configuration carries a URL; the raw HTTP path needs a `host:port` and a
//! request path. A bare host defaults to `/v1/traces`.
//!
//! Exports: `Fn` (crate-visible).

pub(crate) fn Fn(Endpoint:&str) -> (String, String) {
	let WithoutScheme = Endpoint
		.strip_prefix("http://")
		.or_else(|| Endpoint.strip_prefix("https://"))
		.unwrap_or(Endpoint);

	let (HostPort, Path) = match WithoutScheme.split_once('/') {
		Some((HP, Rest)) => {
			(HP.to_string(), format!("/{}", Rest.trim_start_matches('/')))
		},

		None => (WithoutScheme.to_string(), "/v1/traces".to_string()),
	};

	let PathFinal = if Path == "/" { "/v1/traces".to_string() } else { Path };

	(HostPort, PathFinal)
}
