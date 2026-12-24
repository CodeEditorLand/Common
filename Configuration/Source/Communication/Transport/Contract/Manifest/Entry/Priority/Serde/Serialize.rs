//! # Transport::Manifest::Entry::Priority::Serde::Serialize: serialize a priority lane by its declared name

use serde::Serializer;

use crate::IPC::Channel::Priority;

/// Serialize a priority lane by its declared name.
pub fn Fn<S>(
	Value:&Priority::Enum,

	State:S,
) -> Result<S::Ok, S::Error>
where
	S: Serializer, {
	State.serialize_str(super::super::Name::Fn(Value))
}
