//! # Transport::Request: a protocol-agnostic request
//!
//! ## Contract
//!
//! - `Struct::New(Method) -> Self`: generates a correlation id and creation
//!   timestamp; metadata and payload are empty and no transport hint is set.
//! - `WithCorrelationIdentifier`/`WithPayload`/`WithMetadata`/
//!   `WithMetadataMap`/`WithTransportHint`: chainable setters; `WithTimeout`
//!   and `WithPriority` write `timeout_ms` and `priority` into `Metadata`.
//! - `TimeoutMilliseconds() -> Option<u64>` and `Priority() -> Option<u32>`:
//!   parse those metadata keys; an absent key yields `None`.
//! - `Validate() -> Result<(), String>`: refuses an empty `Method`, an empty
//!   `CorrelationIdentifier` when present, a non-numeric or zero `timeout_ms`,
//!   a non-numeric `priority`, an empty or non-token metadata key and a
//!   metadata value containing a control character (mechanism: `Result`).
//! - `MUST NOT` treat a present but unparseable `timeout_ms` as "no deadline":
//!   `Validate` rejects it.
//!
//! ## Limits
//!
//! - No protocol-level method syntax is checked; dot notation is a convention,
//!   not a validated grammar.
//! - Metadata keys other than `timeout_ms` and `priority` have no checked
//!   meaning: `Validate` checks only that keys are non-empty tokens and values
//!   contain no control characters.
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

			CreatedAt:Timestamp::System::Struct::Now(),

			Metadata:HashMap::new(),

			Method:Method.into(),

			Payload:Vec::new(),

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

	/// Validates the request's method, correlation id and numeric metadata.
	///
	/// # Errors
	///
	/// Returns a message when `Method` is empty, `CorrelationIdentifier` is
	/// present but empty, `timeout_ms` is not a positive number, or
	/// `priority` is not a number.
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

		for (Key, Value) in &self.Metadata {
			if Key.is_empty() {
				return Err("metadata key cannot be empty".to_string());
			}

			if !Key.bytes().all(|Byte| {
				Byte.is_ascii_alphanumeric()

					|| matches!(Byte, b'_' | b'-' | b'.')
			}) {
				return Err(format!("metadata key is not a token: {Key}"));
			}

			if Value.chars().any(char::is_control) {
				return Err(format!(
					"metadata value for {Key} contains a control character"
				));
			}
		}

		Ok(())
	}
}

#[cfg(test)]
pub mod Test {
	//! # Transport::Request::Test: construction, builder and validation
	//!
	//! ## Contract
	//!
	//! - Proves `New` fills a correlation id and timestamp and leaves payload,
	//!   metadata and hint empty; builder setters round-trip; `Validate`
	//!   accepts a valid request and refuses an empty method, empty correlation
	//!   id, malformed/zero `timeout_ms`, malformed `priority`, an empty or
	//!   non-token metadata key and a metadata value with a control character.
	//! - `MUST NOT` accept a malformed or zero deadline: the refusal tests pin
	//!   that `Validate` returns `Err`.
	//!
	//! ## Limits
	//!
	//! - Test-only; it asserts no wire encoding or transport behaviour.
	//! - Test identities: `TestUnifiedRequestCreation`,
	//!   `TestUnifiedRequestBuilder`, `TestUnifiedRequestValidation`,
	//!   `MalformedDeadlineIsRefused`, `MalformedPriorityIsRefused`,
	//!   `MalformedMetadataIsRefused`.

	use super::{super::Type, Struct};

	/// `New` sets a correlation id and leaves payload, metadata and hint
	/// empty.
	#[test]
	fn TestUnifiedRequestCreation() {
		let Request = Struct::New("test.method");

		assert!(!Request.Method.is_empty());

		assert!(Request.CorrelationIdentifier.is_some());

		assert_eq!(Request.Payload, Vec::<u8>::new());

		assert!(Request.Metadata.is_empty());

		assert!(Request.TransportHint.is_none());
	}

	/// Builder setters store payload, metadata, timeout, priority and hint.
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

	/// `Validate` accepts a valid request and refuses an empty method or
	/// correlation id.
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

	#[test]
	fn MalformedMetadataIsRefused() {
		let EmptyKey = Struct::New("valid.method").WithMetadata("", "value");

		assert!(EmptyKey.Validate().is_err());

		let BadKey =
			Struct::New("valid.method").WithMetadata("bad key", "value");

		assert!(BadKey.Validate().is_err());

		let ControlValue =
			Struct::New("valid.method").WithMetadata("key", "line\nbreak");

		assert!(ControlValue.Validate().is_err());

		let Valid = Struct::New("valid.method").WithMetadata(
			"traceparent",

			"00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
		);

		assert!(Valid.Validate().is_ok());
	}
}
