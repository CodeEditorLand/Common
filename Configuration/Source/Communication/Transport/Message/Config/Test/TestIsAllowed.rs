//! # Transport::Config::Test::TestIsAllowed: forbidding a transport wins over an empty allowed list

use super::super::Struct;
use crate::Transport::Type;

/// Forbidding a transport wins over an empty allowed list; a non-empty
/// allowed list restricts selection to its members.
#[test]
fn Fn() {
	let Configuration = Struct::default();

	assert!(Configuration.IsAllowed(Type::Enum::gRPC));

	let Configuration =
		Configuration.WithForbiddenTransport(Type::Enum::gRPC);

	assert!(!Configuration.IsAllowed(Type::Enum::gRPC));

	assert!(Configuration.IsAllowed(Type::Enum::IPC));

	let Configuration =
		Configuration.WithAllowedTransports(vec![Type::Enum::IPC]);

	assert!(!Configuration.IsAllowed(Type::Enum::gRPC));

	assert!(Configuration.IsAllowed(Type::Enum::IPC));
}
