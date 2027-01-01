//! # IPC::Channel::Test::UserActionIsHigh: direct user actions map to High

/// Direct user actions map to `High`.
#[test]
fn Fn() {
	assert_eq!(
		Enum::CommandsExecute.Priority(),
		Priority::ChannelPriorityEnum::High
	);

	assert_eq!(
		Enum::ExtensionsInstall.Priority(),
		Priority::ChannelPriorityEnum::High
	);

	assert_eq!(
		Enum::TerminalSendText.Priority(),
		Priority::ChannelPriorityEnum::High
	);
}

use super::super::super::{Enum, Priority};
