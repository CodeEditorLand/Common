//! # Transport::Response: a protocol-agnostic reply
//!
//! ## Contract
//!
//! - `Success(CorrelationIdentifier, Payload) -> Self` and
//!   `Failure(CorrelationIdentifier, Error, Payload) -> Self`: build a reply
//!   stamped with the current timestamp; `Failure` uses an empty payload when
//!   `Payload` is `None`.
//! - `FromTransportError(CorrelationIdentifier, TransportError) -> Self`:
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

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{
	Correlation,
	Strategy,
	Timestamp,
	Timestamp::Generator::Trait as _,
};

/// A unified response message that can be received over any transport.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// Correlation ID matching the request.
	pub CorrelationIdentifier:Correlation::Type,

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

impl Struct {

	/// Creates a new successful response with the given correlation ID and
	/// payload.
	pub fn Success(
		CorrelationIdentifier:Correlation::Type,

		Payload:Vec<u8>,
	) -> Self {
		Self {
			CorrelationIdentifier,

			Error:None,

			GeneratedAt:Timestamp::System::Struct::Now(),

			Metadata:HashMap::new(),

			Payload,

			Success:true,
		}
	}

	/// Creates a new error response with the given correlation ID and error.
	pub fn Failure(
		CorrelationIdentifier:Correlation::Type,

		Error:Error::Struct,

		Payload:Option<Vec<u8>>,
	) -> Self {
		Self {
			CorrelationIdentifier,

			Error:Some(Error),

			GeneratedAt:Timestamp::System::Struct::Now(),

			Metadata:HashMap::new(),

			Payload:C!(Payload |> Default),

			Success:false,
		}
	}

	/// Creates a new error response from a transport error.
	pub fn FromTransportError(
		CorrelationIdentifier:Correlation::Type,

		TransportError:&super::Error::Struct,
	) -> Self {
		Self::Failure(
			CorrelationIdentifier,

			Error::Struct {
				Code:TransportError.Code,
				Details:HashMap::new(),
				Message:TransportError.Message.clone(),
			},

			None,
		)
	}

	/// Adds metadata to the response.
	pub fn WithMetadata(
		mut self,

		Key:impl Into<String>,

		Value:impl Into<String>,
	) -> Self {
		self.Metadata.insert(Key.into(), Value.into());

		self
	}

	/// Sets the entire metadata map.
	pub fn WithMetadataMap(mut self, Metadata:HashMap<String, String>) -> Self {
		self.Metadata = Metadata;

		self
	}

	/// Gets the error code if this is an error response.
	pub fn ErrorCode(&self) -> Option<Strategy::Code::Enum> {
		self.Error.as_ref().map(|ErrorInfo| ErrorInfo.Code)
	}

	/// Checks if this response is a success.
	pub fn IsSuccess(&self) -> bool { self.Success }

	/// Checks if this response is an error.
	pub fn IsError(&self) -> bool { !self.Success }

	/// Validates the response's correlation id and success/error agreement.
	///
	/// # Errors
	///
	/// Returns a message when `CorrelationIdentifier` is empty, when
	/// `Success` is `true` and `Error` is set, or when `Success` is `false`
	/// and `Error` is absent.
	pub fn Validate(&self) -> Result<(), String> {
		if self.CorrelationIdentifier.is_empty() {
			return Err("correlation_id cannot be empty".to_string());
		}

		if self.Success && self.Error.is_some() {
			return Err("success response must not have error".to_string());
		}

		C!(Guard(
			self.Success || self.Error.is_some(),

			"error response must have error field".to_string()
		));

		Ok(())
	}
}

/// The error carried by a failed response.
pub mod Error;

/// Response construction and validation tests.
#[cfg(test)]
pub mod Test;
