//! # Transport::Type::Test::TestTransportTypeFromString: parsing is case-insensitive and an invalid spelling is refused

/// Parsing is case-insensitive and an invalid spelling is refused.
#[test]
fn Fn() {

	assert_eq!("gRPC".parse::<Enum>().unwrap(), Enum::gRPC);

	assert_eq!("grpc".parse::<Enum>().unwrap(), Enum::gRPC);

	assert_eq!("IPC".parse::<Enum>().unwrap(), Enum::IPC);

	assert_eq!("WASM".parse::<Enum>().unwrap(), Enum::WASM);

	assert!("invalid".parse::<Enum>().is_err());
}

use super::super::Enum;
