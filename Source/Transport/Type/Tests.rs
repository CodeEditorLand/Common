//! # Transport::Type::Tests: enum round-trip and detector
//!
//! Test identities preserved: `TestTransportTypeAsString`,
//! `TestTransportTypeFromString`, `TestDefaultDetector`.
//!
//! Exports: none - this module is test-only.

use super::{Default, Detector, Enum};

#[test]
fn TestTransportTypeAsString() {
	assert_eq!(Enum::gRPC.AsString(), "gRPC");

	assert_eq!(Enum::IPC.AsString(), "IPC");

	assert_eq!(Enum::WASM.AsString(), "WASM");

	assert_eq!(Enum::Unknown.AsString(), "unknown");
}

#[test]
fn TestTransportTypeFromString() {
	assert_eq!("gRPC".parse::<Enum>().unwrap(), Enum::gRPC);

	assert_eq!("grpc".parse::<Enum>().unwrap(), Enum::gRPC);

	assert_eq!("IPC".parse::<Enum>().unwrap(), Enum::IPC);

	assert_eq!("WASM".parse::<Enum>().unwrap(), Enum::WASM);

	assert!("invalid".parse::<Enum>().is_err());
}

#[test]
fn TestDefaultDetector() {
	let Available = Default::Struct::ListAvailable();

	assert!(Available.contains(&Enum::gRPC));
}
