//! # IPC::Channel::Test::RejectsUnknown: an unknown or empty wire string is refused

use std::str::FromStr;

use super::super::super::Enum;

/// An unknown or empty wire string is refused.
#[test]
fn Fn() {
	assert!(Enum::from_str("nope:nope").is_err());

	assert!(Enum::from_str("").is_err());
}
