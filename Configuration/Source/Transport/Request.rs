//! # Transport::Request: a protocol-agnostic request
//!
//! ## What this is
//!
//! A unified request message usable over any transport: optional correlation
//! ID, dot-notation method, binary payload, metadata, creation timestamp and
//! optional transport hint.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; `Validate` and the
//!   transport own checking a request's consistency.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{
	Correlation,
	Correlation::Generator::Trait as _,
	Timestamp,
	Timestamp::Generator::Trait as _,
	Type,
};

/// A unified request message that can be sent over any transport.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Unique correlation ID for request/response matching.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CorrelationIdentifier:Option<Correlation::Type>,

	/// The method to invoke, using dot notation (e.g., "fileSystem.readFile").
	pub Method:String,

	/// Binary payload containing serialized parameters for the method.
	pub Payload:Vec<u8>,

	/// Optional metadata for the request.
	#[serde(skip_serializing_if = "HashMap::is_empty")]
	pub Metadata:HashMap<String, String>,

	/// The timestamp when the request was created (microseconds since Unix
	/// epoch).
	pub CreatedAt:Timestamp::Type,

	/// Optional hint for preferred transport type.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub TransportHint:Option<Type::Enum>,
}

impl Struct {
	/// Creates a new request with the given method.
	pub fn New(Method:impl Into<String>) -> Self {
		Self {
			CorrelationIdentifier:Some(Correlation::UUID::Struct::Generate()),

			Method:Method.into(),

			Payload:Vec::new(),

			Metadata:HashMap::new(),

			CreatedAt:Timestamp::System::Struct::Now(),

			TransportHint:None,
		}
	}

	/// Sets the correlation ID explicitly.
	pub fn WithCorrelationIdentifier(
		mut self,

		CorrelationIdentifier:Correlation::Type,
	) -> Self {
		self.CorrelationIdentifier = Some(CorrelationIdentifier);

		self
	}

	/// Sets the binary payload.
	pub fn WithPayload(mut self, Payload:Vec<u8>) -> Self {
		self.Payload = Payload;

		self
	}

	/// Adds a metadata key-value pair.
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

	/// Sets the request timeout in milliseconds.
	pub fn WithTimeout(mut self, TimeoutMilliseconds:u64) -> Self {
		self.Metadata
			.insert("timeout_ms".to_string(), TimeoutMilliseconds.to_string());

		self
	}

	/// Sets the request priority.
	pub fn WithPriority(mut self, Priority:u32) -> Self {
		self.Metadata.insert("priority".to_string(), Priority.to_string());

		self
	}

	/// Sets the preferred transport type.
	pub fn WithTransportHint(mut self, TransportKind:Type::Enum) -> Self {
		self.TransportHint = Some(TransportKind);

		self
	}

	/// Gets the timeout from metadata, if present.
	pub fn TimeoutMilliseconds(&self) -> Option<u64> {
		C!(Meta_Option(self.Metadata, "timeout_ms"))
	}

	/// Gets the priority from metadata, if present.
	pub fn Priority(&self) -> Option<u32> {
		C!(Meta_Option(self.Metadata, "priority"))
	}

	/// Validates the request.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Method.is_empty() {
			return Err("method cannot be empty".to_string());
		}

		match &self.CorrelationIdentifier {
			Some(Identifier) => {
				if Identifier.is_empty() {
					return Err("correlation_id cannot be empty if specified"
						.to_string());
				}
			},

			None => {},
		}

		// A present but unparseable deadline is a malformed request, not "no
		// deadline": silently dropping it would run the request unbounded.
		match self.Metadata.get("timeout_ms") {
			Some(Raw) => {
				match Raw.parse::<u64>() {
					Ok(0) => {
						return Err(
							"timeout_ms must be greater than zero".to_string()
						);
					},

					Ok(_) => {},

					Err(_) => {
						return Err(format!(
							"timeout_ms is not a number: {Raw}"
						));
					},
				}
			},

			None => {},
		}

		match self.Metadata.get("priority") {
			Some(Raw) => {
				if Raw.parse::<u32>().is_err() {
					return Err(format!("priority is not a number: {Raw}"));
				}
			},

			None => {},
		}

		Ok(())
	}
}

#[cfg(test)]
pub mod Test {

	//! # Transport::Request::Test: construction, builder and validation
	//!
	//! ## What this is
	//!
	//! The test-only module covering request creation, builder chaining and
	//! validation; test identities preserved: `TestUnifiedRequestCreation`,
	//! `TestUnifiedRequestBuilder`, `TestUnifiedRequestValidation`.
	//!
	//! ## What it refuses
	//!
	//! - Nothing: it is test-only; invalid requests are asserted to fail
	//!   validation.

	use super::{super::Type, Struct};

	#[test]
	fn TestUnifiedRequestCreation() {
		let Request = Struct::New("test.method");

		assert!(!Request.Method.is_empty());

		assert!(Request.CorrelationIdentifier.is_some());

		assert_eq!(Request.Payload, Vec::<u8>::new());

		assert!(Request.Metadata.is_empty());

		assert!(Request.TransportHint.is_none());
	}

	#[test]
	fn TestUnifiedRequestBuilder() {
		let Request = Struct::New("fileSystem.readFile")
			.WithPayload(b"{\"path\": \"/tmp/test.txt\"}".to_vec())
			.WithTimeout(5000)
			.WithPriority(10)
			.WithMetadata(
				"traceparent",
				"00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
			)
			.WithTransportHint(Type::Enum::gRPC);

		assert_eq!(Request.Method, "fileSystem.readFile");

		assert_eq!(Request.Payload, b"{\"path\": \"/tmp/test.txt\"}");

		assert_eq!(Request.TimeoutMilliseconds(), Some(5000));

		assert_eq!(Request.Priority(), Some(10));

		assert_eq!(Request.TransportHint, Some(Type::Enum::gRPC));

		assert!(Request.Metadata.contains_key("traceparent"));
	}

	#[test]
	fn TestUnifiedRequestValidation() {
		let mut Request = Struct::New("valid.method");

		assert!(Request.Validate().is_ok());

		Request.Method = String::new();

		assert!(Request.Validate().is_err());

		Request.Method = "valid.method".to_string();

		Request.CorrelationIdentifier = Some("".to_string());

		assert!(Request.Validate().is_err());
	}

	/// A deadline that cannot be parsed must be refused: dropping it silently
	/// would run the request with no bound at all.
	#[test]
	fn MalformedDeadlineIsRefused() {
		let Request =
			Struct::New("valid.method").WithMetadata("timeout_ms", "soon");

		assert!(Request.Validate().is_err());

		let Zero = Struct::New("valid.method").WithMetadata("timeout_ms", "0");

		assert!(Zero.Validate().is_err());

		let Valid = Struct::New("valid.method").WithTimeout(5000);

		assert!(Valid.Validate().is_ok());
	}

	#[test]
	fn MalformedPriorityIsRefused() {
		let Request =
			Struct::New("valid.method").WithMetadata("priority", "high");

		assert!(Request.Validate().is_err());

		let Valid = Struct::New("valid.method").WithPriority(5);

		assert!(Valid.Validate().is_ok());
	}
}
