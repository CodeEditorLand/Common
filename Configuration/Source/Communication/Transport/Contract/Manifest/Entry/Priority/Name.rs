//! # Transport::Manifest::Entry::Priority::Name: the scheduling lane name of a Priority value

/// The scheduling lane name of a `Priority::ChannelPriorityEnum` value.
pub fn Fn(Priority:&Priority::ChannelPriorityEnum) -> &'static str {

	match Priority {
		Priority::ChannelPriorityEnum::High => "High",

		Priority::ChannelPriorityEnum::Normal => "Normal",

		Priority::ChannelPriorityEnum::Low => "Low",
	}
}

use crate::IPC::Channel::Priority;
