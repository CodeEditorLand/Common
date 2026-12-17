//! # Transport::Type::Test: enum round-trip and detector
//!
//! ## What this is
//!
//! The test-only module covering `Transport::Type::Enum` string round-trips
//! and the default detector; test identities preserved:
//! `TestTransportTypeAsString`, `TestTransportTypeFromString`,
//! `TestDefaultDetector`.
//!
//! ## What it refuses
//!
//! - Nothing: it is test-only; an invalid transport string is asserted to fail
//!   parsing rather than being accepted.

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
