//! # Transport::Response::Error: the failure a response carries
//!
//! ## What this is
//!
//! The error carried inside a transport response: a `Strategy::Code::Enum`,
//! a human-readable message and optional key-value details, with `New`,
//! `WithDetail` and `Display`/`Error` implementations.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data type; the transport owns
//!   classifying failures into codes.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::super::Strategy::Code;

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

impl Struct {
	/// Creates a new error with the given code and message.
	pub fn New(Code:Code::Enum, Message:impl Into<String>) -> Self {
		Self { Code, Details:HashMap::new(), Message:Message.into() }
	}

	/// Adds a detail key-value pair to the error.
	pub fn WithDetail(
		mut self,

		Key:impl Into<String>,

		Value:impl Into<String>,
	) -> Self {
		self.Details.insert(Key.into(), Value.into());

		self
	}
}

impl std::fmt::Display for Struct {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{} (code: {:?})", self.Message, self.Code)?;

		if !self.Details.is_empty() {
			let DetailsString:Vec<String> = self
				.Details
				.iter()
				.map(|(Key, Value)| format!("{}={}", Key, Value))
				.collect();

			write!(Formatter, " [{}]", DetailsString.join(", "))?;
		}

		Ok(())
	}
}

impl std::error::Error for Struct {}
