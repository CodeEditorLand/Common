//! # IPC::Channel::Test::BackgroundIsLow: background work maps to Low

/// Background work maps to `Low`.
#[test]
fn Fn() {

	assert_eq!(Enum::SearchFindInFiles.Priority(), Priority::Enum::Low);

	assert_eq!(Enum::LoggerInfo.Priority(), Priority::Enum::Low);
}

use super::super::super::{Enum, Priority};
