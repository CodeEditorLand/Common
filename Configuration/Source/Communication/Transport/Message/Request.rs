//! # Transport::Request: a protocol-agnostic request
//!
//! ## Contract
//!
//! - `Struct::New(Method) -> Self`: generates a correlation id and creation
//!   timestamp; metadata and payload are empty and no transport hint is set.
//! - `WithCorrelationID`/`WithPayload`/`WithMetadata`/
//!   `WithMetadataMap`/`WithTransportHint`: chainable setters; `WithTimeout`
//!   and `WithPriority` write `timeout_ms` and `priority` into `Metadata`.
//! - `TimeoutMilliseconds() -> Option<u64>` and `Priority() -> Option<u32>`:
//!   parse those metadata keys; an absent key yields `None`.
//! - `Validate() -> Result<(), String>`: refuses an empty `Method`, an empty
//!   `CorrelationID` when present, a non-numeric or zero `timeout_ms`, a
//!   non-numeric `priority`, an empty or non-token metadata key and a metadata
//!   value containing a control character (mechanism: `Result`).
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

/// A unified request message that can be sent over any transport.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageRequestRow {
	/// Unique correlation ID for request/response matching.
	#[serde(
		rename = "correlationID",
		alias = "CorrelationIdentifier",
		skip_serializing_if = "Option::is_none"
	)]
	pub CorrelationID: Option<Correlation::TimeCorrelationType>,

	/// The method to invoke, using dot notation (e.g., "fileSystem.readFile").
	pub Method: String,

	/// Binary payload containing serialized parameters for the method.
	pub Payload: Vec<u8>,

	/// Optional metadata for the request.
	#[serde(skip_serializing_if = "BBTreeMap::is_empty")]
	pub Metadata: BBTreeMap<String, String>,

	/// The timestamp when the request was created (microseconds since Unix
	/// epoch).
	pub CreatedAt: Timestamp::TimeTimestamp,

	/// Optional hint for preferred transport type.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub TransportHint: Option<Type::TransportMessageEnum>,
}

/// Request construction.
pub mod Build;

/// Metadata reads: `Priority` and `TimeoutMilliseconds`.
pub mod Read;

/// Request validation.
pub mod Check;

/// Chainable request setters.
pub mod With;

/// Request construction, builder and validation tests.
#[cfg(test)]
pub mod Test;

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};
