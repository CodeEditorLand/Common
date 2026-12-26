//! # Transport::Type::Test::TestTransportTypeAsString: the four canonical spellings are returned by AsString

/// The four canonical spellings are returned by `AsString`.
#[test]
fn Fn() {

	assert_eq!(Enum::gRPC.AsString(), "gRPC");

	assert_eq!(Enum::IPC.AsString(), "IPC");

	assert_eq!(Enum::WASM.AsString(), "WASM");

	assert_eq!(Enum::Unknown.AsString(), "unknown");
}

use super::super::Enum;
