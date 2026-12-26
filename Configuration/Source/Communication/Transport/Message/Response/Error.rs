//! # Transport::Response::Error: the failure a response carries
//!
//! ## Contract
//!
//! - `Struct::New(Code, Message) -> Self`: builds a failure with empty
//!   `Details`.
//! - `WithDetail(Key, Value) -> Self`: inserts one key-value pair into
//!   `Details`.
//! - `Display` renders the message, the debug form of `Code`, and every detail
//!   pair as `key=value`, in ascending key order.
//!
//! ## Limits
//!
//! - `Details` serializes in `HashMap` iteration order.
//! - Nothing at this level: it is a plain data type; the transport owns
//!   classifying failures into codes.

/// Error information within a response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// Error code indicating the failure type.
	pub Code:Code::Enum,

	/// Human-readable error message.
	pub Message:String,

	/// Optional additional details as key-value pairs.
	#[serde(skip_serializing_if = "HashMap::is_empty")]
	pub Details:HashMap<String, String>,
}

mod ImplDisplay;

mod ImplError;

mod New;

mod WithDetail;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::Strategy::Code;
