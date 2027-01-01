//! # Transport::Type::Test::TestTransportTypeFromString: parsing is case-insensitive and an invalid spelling is refused

/// Parsing is case-insensitive and an invalid spelling is refused.
#[test]
fn Fn() {
	assert_eq!(
		"gRPC".parse::<TransportMessageEnum>().unwrap(),
		TransportMessageEnum::gRPC
	);

	assert_eq!(
		"grpc".parse::<TransportMessageEnum>().unwrap(),
		TransportMessageEnum::gRPC
	);

	assert_eq!(
		"IPC".parse::<TransportMessageEnum>().unwrap(),
		TransportMessageEnum::IPC
	);

	assert_eq!(
		"WASM".parse::<TransportMessageEnum>().unwrap(),
		TransportMessageEnum::WASM
	);

	assert!("invalid".parse::<TransportMessageEnum>().is_err());
}

use super::super::TransportMessageEnum;
