//! # Transport::Request::Test::TestUnifiedRequestBuilder: builder setters store payload, metadata, timeout, priority and hint

/// Builder setters store payload, metadata, timeout, priority and hint.
#[test]
fn Fn() {

	let Request = MessageRequestRow::New("fileSystem.readFile")
		.WithPayload(b"{\"path\": \"/tmp/test.txt\"}".to_vec())
		.WithTimeout(5000)
		.WithPriority(10)
		.WithMetadata(
			"traceparent",

			"00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
		)
		.WithTransportHint(Type::TransportMessageEnum::gRPC);

	assert_eq!(Request.Method, "fileSystem.readFile");

	assert_eq!(Request.Payload, b"{\"path\": \"/tmp/test.txt\"}");

	assert_eq!(Request.TimeoutMilliseconds(), Some(5000));

	assert_eq!(Request.Priority(), Some(10));

	assert_eq!(Request.TransportHint, Some(Type::TransportMessageEnum::gRPC));

	assert!(Request.Metadata.contains_key("traceparent"));
}

use super::super::{super::Type, MessageRequestRow};
