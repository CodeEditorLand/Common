//! # Transport::Policy::Vocabulary::ErrorShape: the error payload a carrier returns

/// The error payload a carrier returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Vine's `RPCError { code, message, data }`.
	RPCError,

	/// A JSON-RPC-style `error` field.
	JSONError,

	/// A structured transport error object.
	StructuredError,

	/// Upstream VS Code's opaque error bytes.
	OpaqueBytes,
}

/// Every error shape in table order.
#[path = "ErrorShape/All.rs"]
pub mod All;

/// Canonical error shape spelling.
#[path = "ErrorShape/As_Str.rs"]
pub mod As_Str;
