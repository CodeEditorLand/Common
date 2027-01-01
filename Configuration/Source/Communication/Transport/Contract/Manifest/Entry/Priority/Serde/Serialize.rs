//! # Transport::Manifest::Entry::Priority::Serde::Serialize: serialize a priority lane by its declared name

/// Serialize a priority lane by its declared name.
pub fn Fn<S>(
	Value: &Priority::ChannelPriorityEnum,

	State: S,
) -> Result<S::Ok, S::Error>
where
	S: Serializer, {
	State.serialize_str(super::super::Name::Fn(Value))
}

use serde::Serializer;

use crate::IPC::Channel::Priority;
