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
//! - `Details` serializes in `BBTreeMap` iteration order.
//! - Nothing at this level: it is a plain data type; the transport owns
//!   classifying failures into codes.

/// Error information within a response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResponseErrorRow {
	/// Error code indicating the failure type.
	pub Code: Code::StrategyCodeEnum,

	/// Human-readable error message.
	pub Message: String,

	/// Optional additional details as key-value pairs.
	#[serde(skip_serializing_if = "BBTreeMap::is_empty")]
	pub Details: BBTreeMap<String, String>,
}

mod ImplDisplay;

mod ImplError;

mod New;

mod WithDetail;

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::Strategy::Code;
