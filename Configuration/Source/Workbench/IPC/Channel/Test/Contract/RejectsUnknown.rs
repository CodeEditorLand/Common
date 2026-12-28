//! # IPC::Channel::Test::RejectsUnknown: an unknown or empty wire string is refused

/// An unknown or empty wire string is refused.
#[test]
fn Fn() {

	assert!(Enum::from_str("nope:nope").is_err());

	assert!(Enum::from_str("").is_err());
}

use std::str::FromStr;

use super::super::super::Enum;
