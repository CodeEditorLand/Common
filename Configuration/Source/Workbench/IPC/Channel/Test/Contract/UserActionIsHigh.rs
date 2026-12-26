//! # IPC::Channel::Test::UserActionIsHigh: direct user actions map to High

/// Direct user actions map to `High`.
#[test]
fn Fn() {

	assert_eq!(Enum::CommandsExecute.Priority(), Priority::Enum::High);

	assert_eq!(Enum::ExtensionsInstall.Priority(), Priority::Enum::High);

	assert_eq!(Enum::TerminalSendText.Priority(), Priority::Enum::High);
}

use super::super::super::{Enum, Priority};
