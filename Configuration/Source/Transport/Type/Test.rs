//! # Transport::Type::Test: enum round-trip and detector
//!
//! ## Contract
//!
//! - Proves `AsString` returns the four canonical spellings, `FromStr` accepts
//!   them case-insensitively and refuses `"invalid"`, and the default detector
//!   lists `gRPC`.
//! - `MUST NOT` accept an invalid transport spelling: the parse test pins
//!   `Err`.
//!
//! ## Limits
//!
//! - Test-only; it asserts no transport behaviour.
//! - Test identities: `TestTransportTypeAsString`,
//!   `TestTransportTypeFromString`, `TestDefaultDetector`.

use super::{Default, Detector, Enum};

/// The four canonical spellings are returned by `AsString`.
#[test]
fn TestTransportTypeAsString() {

	assert_eq!(Enum::gRPC.AsString(), "gRPC");

	assert_eq!(Enum::IPC.AsString(), "IPC");

	assert_eq!(Enum::WASM.AsString(), "WASM");

	assert_eq!(Enum::Unknown.AsString(), "unknown");
}

/// Parsing is case-insensitive and an invalid spelling is refused.
#[test]
fn TestTransportTypeFromString() {

	assert_eq!("gRPC".parse::<Enum>().unwrap(), Enum::gRPC);

	assert_eq!("grpc".parse::<Enum>().unwrap(), Enum::gRPC);

	assert_eq!("IPC".parse::<Enum>().unwrap(), Enum::IPC);

	assert_eq!("WASM".parse::<Enum>().unwrap(), Enum::WASM);

	assert!("invalid".parse::<Enum>().is_err());
}

/// The default detector reports gRPC as available.
#[test]
fn TestDefaultDetector() {

	let Available = Default::Struct::ListAvailable();

	assert!(Available.contains(&Enum::gRPC));
}
