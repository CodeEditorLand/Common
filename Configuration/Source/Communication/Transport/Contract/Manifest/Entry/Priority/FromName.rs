//! # Transport::Manifest::Entry::Priority::FromName: parse a Priority from its declared lane name

/// Parse a `Priority::Enum` from its declared lane name.
pub fn Fn(Name:&str) -> Option<Priority::Enum> {

	match Name {
		"High" => Some(Priority::Enum::High),

		"Normal" => Some(Priority::Enum::Normal),

		"Low" => Some(Priority::Enum::Low),

		_ => None,
	}
}

use crate::IPC::Channel::Priority;
