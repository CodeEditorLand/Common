//! # Transport::Response: a protocol-agnostic reply
//!
//! ## Contract
//!
//! - `Success(CorrelationID, Payload) -> Self` and
//!   `Failure(CorrelationID, Error, Payload) -> Self`: build a reply
//!   stamped with the current timestamp; `Failure` uses an empty payload when
//!   `Payload` is `None`.
//! - `FromTransportError(CorrelationID, TransportError) -> Self`:
//!   builds a failure carrying the transport error's code and message only; the
//!   transport error's details and context are dropped.
//! - `IsSuccess() -> bool` and `IsError() -> bool` read the `Success` flag;
//!   `ErrorCode() -> Option<Strategy::Code::Enum>` reads the error's code.
//! - `Validate() -> Result<(), String>`: refuses an empty correlation id, a
//!   success carrying an error, and a failure carrying no error (mechanism:
//!   `Result`/`C!` guard).
//!
//! ## Limits
//!
//! - `Validate` does not require a payload on success or check payload
//!   encoding.
//! - Nothing at this level: it is a plain data struct; `Validate` and the
//!   transport own checking a reply's consistency.

/// A unified response message that can be received over any transport.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Correlation ID matching the request.
	#[serde(
		rename = "correlationID",
		alias = "CorrelationIdentifier",
		alias = "correlationId"
	)]
	pub CorrelationID:Correlation::Type,

	/// Success flag indicating whether the operation completed successfully.
	pub Success:bool,

	/// Binary payload containing the serialized result (if `Success = true`).
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub Payload:Vec<u8>,

	/// Error information when `Success = false`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Error:Option<Error::Struct>,

	/// Additional response metadata.
	#[serde(skip_serializing_if = "HashMap::is_empty")]
	pub Metadata:HashMap<String, String>,

	/// Timestamp when the response was generated (microseconds since Unix
	/// epoch).
	pub GeneratedAt:Timestamp::Type,
}

/// Response construction.
pub mod Build;

/// Response reads: `ErrorCode`, `IsError` and `IsSuccess`.
pub mod Read;

/// Response validation.
pub mod Check;

/// Chainable response setters.
pub mod With;

/// The error carried by a failed response.
pub mod Error;

/// Response construction and validation tests.
#[cfg(test)]
pub mod Test;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};
