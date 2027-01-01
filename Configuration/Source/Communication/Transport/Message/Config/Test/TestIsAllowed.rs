//! # Transport::Config::Test::TestIsAllowed: forbidding a transport wins over an empty allowed list

/// Forbidding a transport wins over an empty allowed list; a non-empty
/// allowed list restricts selection to its members.
#[test]
fn Fn() {
	let Configuration = MessageConfiguration::default();

	assert!(Configuration.IsAllowed(Type::TransportMessageEnum::gRPC));

	let Configuration =
		Configuration.WithForbiddenTransport(Type::TransportMessageEnum::gRPC);

	assert!(!Configuration.IsAllowed(Type::TransportMessageEnum::gRPC));

	assert!(Configuration.IsAllowed(Type::TransportMessageEnum::IPC));

	let Configuration = Configuration
		.WithAllowedTransports(vec![Type::TransportMessageEnum::IPC]);

	assert!(!Configuration.IsAllowed(Type::TransportMessageEnum::gRPC));

	assert!(Configuration.IsAllowed(Type::TransportMessageEnum::IPC));
}

use super::super::MessageConfiguration;
use crate::Transport::Type;
