//! # Telemetry::EmitOTLPSpan::Endpoint::Scheme: the transport the endpoint names

/// The transport the endpoint names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointSchemeEnum {

	/// A plaintext `http://` endpoint, which the raw exporter can speak.
	Plaintext,
}
