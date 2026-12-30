//! # Transport::Manifest::Entry::Priority::Name: the scheduling lane name of a Priority value

/// The scheduling lane name of a `Priority::Enum` value.
pub fn Fn(Priority:&Priority::Enum) -> &'static str {

	match Priority {
		Priority::Enum::High => "High",

		Priority::Enum::Normal => "Normal",

		Priority::Enum::Low => "Low",
	}
}

use crate::IPC::Channel::Priority;
