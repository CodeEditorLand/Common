//! # Transport::Error::Test::TestTransportErrorConstruction: Connection sets ConnectionFailed and carries the message

/// `Connection` sets `ConnectionFailed` and carries the message.
#[test]
fn Fn() {

	let Error = Struct::Connection("Connection refused");

	assert_eq!(Error.Code, Code::Enum::ConnectionFailed);

	assert!(Error.Message.contains("Connection refused"));
}

use super::super::Struct;

use crate::Transport::Strategy::Code;
