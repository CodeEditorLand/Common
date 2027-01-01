//! # Transport::Type::Test::TestTransportTypeAsString: the four canonical spellings are returned by AsString

/// The four canonical spellings are returned by `AsString`.
#[test]
fn Fn() {

	assert_eq!(TransportMessageEnum::gRPC.AsString(), "gRPC");

	assert_eq!(TransportMessageEnum::IPC.AsString(), "IPC");

	assert_eq!(TransportMessageEnum::WASM.AsString(), "WASM");

	assert_eq!(TransportMessageEnum::Unknown.AsString(), "unknown");
}

use super::super::TransportMessageEnum;
