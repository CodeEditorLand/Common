//! # Transport::Manifest::Entry::Priority::Name: the scheduling lane name of a Priority value

use crate::IPC::Channel::Priority;

/// The scheduling lane name of a `Priority::Enum` value.
pub fn Fn(Priority:&Priority::Enum) -> &'static str {
	match Priority {
		Priority::Enum::High => "High",

		Priority::Enum::Normal => "Normal",

		Priority::Enum::Low => "Low",
	}
}
