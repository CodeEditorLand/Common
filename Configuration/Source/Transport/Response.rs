//! # Transport::Response: a protocol-agnostic reply
//!
//! ## What this is
//!
//! A unified response message usable over any transport: correlation ID,
//! success flag, binary payload, optional `Error::Struct`, metadata and the
//! generation timestamp.
//!
//! ## What it refuses
//!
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

			Success:true,

			Payload,

			Error:None,

			Metadata:HashMap::new(),

			GeneratedAt:Timestamp::System::Struct::Now(),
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

			Success:false,

			Payload:C!(Payload |> Default),

			Error:Some(Error),

			Metadata:HashMap::new(),

			GeneratedAt:Timestamp::System::Struct::Now(),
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
				Message:TransportError.Message.clone(),
				Details:HashMap::new(),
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

	/// Validates the response.
	pub fn Validate(&self) -> Result<(), String> {
		if self.CorrelationIdentifier.is_empty() {
			return Err("correlation_id cannot be empty".to_string());
		}

		if self.Success && self.Error.is_some() {
			return Err("success response must not have error".to_string());
		}

		if !self.Success && self.Error.is_none() {
			return Err("error response must have error field".to_string());
		}

		Ok(())
	}
}

/// The error carried by a failed response.
pub mod Error;

/// Response construction and validation tests.
#[cfg(test)]
pub mod Test;
