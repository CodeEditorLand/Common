//! # Transport::Manifest::Entry::Reference::HandlerRef: a reference to one handler row

/// A reference to one handler row (`HandlerRegistry` key).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceHandlerRef {
	/// The wire name the handler is registered under.
	pub Wire: String,

	/// The handler module path (e.g. `Configuration::Get`).
	pub Module: String,

	/// The handler function name (`Route` or `Fn`).
	pub Function: String,
}

/// A handler reference with the given wire, module and function.
mod New;

/// Validate the handler reference.
mod Validate;

use serde::{Deserialize, Serialize};
