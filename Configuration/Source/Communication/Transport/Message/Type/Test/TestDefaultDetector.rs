//! # Transport::Type::Test::TestDefaultDetector: the default detector reports gRPC as available

/// The default detector reports gRPC as available.
#[test]
fn Fn() {

	assert!(Default::Struct::ListAvailable().contains(&Enum::gRPC));
}

use super::super::{Default, Enum};
