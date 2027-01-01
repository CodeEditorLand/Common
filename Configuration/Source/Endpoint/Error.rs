//! # Common::Endpoint::Error: endpoint table validation refusals
//!
//! ## Contract
//!
//! - `EndpointErrorEnum`: `Empty_Field`, `Invalid_Port`, `Duplicate_Service`,
//!   `Duplicate_Binding`, `Duplicate_Override`, `Unknown_Service` and
//!   `Invalid_Override`.
//!
//! ## Limits
//!
//! - Carries the offending name or port for deterministic diagnostics.

/// Why an endpoint table or override was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndpointErrorEnum {

	/// A required text field was empty.
	Empty_Field(String),

	/// A default port was zero.
	Invalid_Port(String),

	/// Two rows declared the same service.
	Duplicate_Service(String),

	/// Two rows bound the same default port.
	Duplicate_Binding(u16),

	/// Two rows claimed the same environment override or alias.
	Duplicate_Override(String),

	/// No row declared the requested service.
	Unknown_Service(String),

	/// An override value was not a port in `1..=65535`.
	Invalid_Override(String),
}

/// The endpoint error type.
pub type Error = EndpointErrorEnum;
