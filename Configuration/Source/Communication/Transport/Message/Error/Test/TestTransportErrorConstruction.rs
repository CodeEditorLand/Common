//! # Transport::Error::Test::TestTransportErrorConstruction: Connection sets ConnectionFailed and carries the message

/// `Connection` sets `ConnectionFailed` and carries the message.
#[test]
fn Fn() {

	let Error = MessageErrorRow::Connection("Connection refused");

	assert_eq!(Error.Code, Code::StrategyCodeEnum::ConnectionFailed);

	assert!(Error.Message.contains("Connection refused"));
}

use super::super::MessageErrorRow;

use crate::Transport::Strategy::Code;
