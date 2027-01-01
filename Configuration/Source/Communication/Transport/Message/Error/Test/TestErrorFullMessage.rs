//! # Transport::Error::Test::TestErrorFullMessage: FullMessage includes message, method, correlation id and transport kind

/// `FullMessage` includes message, method, correlation id and transport
/// kind.
#[test]
fn Fn() {

	let Error = MessageErrorRow::Timeout("Operation timed out")
		.WithMethod("get_file")
		.WithCorrelationID("abc-123")
		.WithTransportKind("grpc");

	let FullMessage = Error.FullMessage();

	assert!(FullMessage.contains("Operation timed out"));

	assert!(FullMessage.contains("method: get_file"));

	assert!(FullMessage.contains("correlation_id: abc-123"));

	assert!(FullMessage.contains("transport: grpc"));
}

use super::super::MessageErrorRow;
