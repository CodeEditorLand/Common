//! # IPC::Channel::Test::BackgroundIsLow: background work maps to Low

use super::super::super::{Enum, Priority};

/// Background work maps to `Low`.
#[test]
fn Fn() {
	assert_eq!(Enum::SearchFindInFiles.Priority(), Priority::Enum::Low);

	assert_eq!(Enum::LoggerInfo.Priority(), Priority::Enum::Low);
}
