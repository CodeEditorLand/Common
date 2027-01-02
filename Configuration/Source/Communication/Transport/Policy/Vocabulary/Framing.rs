//! # Transport::Policy::Vocabulary::Framing: how one carrier frames a message on its byte stream

/// How one carrier frames a message on its byte stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// One flag byte, a 4-byte big-endian length, then the body (gRPC).
	gRPCLengthPrefixed,

	/// A 4-byte big-endian length header, then the body.
	LengthPrefixed,

	/// One message per carrier send; no Land length prefix.
	StructuredMessage,
}

/// Every framing in table order.
#[path = "Framing/All.rs"]
pub mod All;

/// Canonical framing spelling.
#[path = "Framing/As_Str.rs"]
pub mod As_Str;
