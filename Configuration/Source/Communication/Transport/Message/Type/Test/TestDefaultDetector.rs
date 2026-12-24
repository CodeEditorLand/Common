//! # Transport::Type::Test::TestDefaultDetector: the default detector reports gRPC as available

use super::super::{Default, Enum};

/// The default detector reports gRPC as available.
#[test]
fn Fn() {
	assert!(Default::Struct::ListAvailable().contains(&Enum::gRPC));
}
