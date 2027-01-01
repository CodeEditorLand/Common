//! # Telemetry::EmitOTLPSpan::Endpoint::Parse: split a collector endpoint into its host, path and scheme

/// Split a collector endpoint into its host, path and scheme.
///
/// A bare host (no scheme) is treated as plaintext, matching the existing
/// configuration default of `http://127.0.0.1:4318`.
///
/// # Errors
///
/// Returns `Err` with a static message when `Endpoint` starts with
/// `https://`, because the raw exporter has no TLS.
pub(crate) fn Fn(
	Endpoint: &str,
) -> Result<super::EmitOTLPSpanEndpoint, &'static str> {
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

	Ok(super::EmitOTLPSpanEndpoint {
		HostPort,
		Path,
		Scheme: Scheme::Plaintext,
	})
}

use super::Scheme::EndpointSchemeEnum as Scheme;
