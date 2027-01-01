//! # Transport::Manifest::Entry::Priority::FromName: parse a Priority from its declared lane name

/// Parse a `Priority::ChannelPriorityEnum` from its declared lane name.
pub fn Fn(Name:&str) -> Option<Priority::ChannelPriorityEnum> {

	match Name {
		"High" => Some(Priority::ChannelPriorityEnum::High),

		"Normal" => Some(Priority::ChannelPriorityEnum::Normal),

		"Low" => Some(Priority::ChannelPriorityEnum::Low),

		_ => None,
	}
}

use crate::IPC::Channel::Priority;
