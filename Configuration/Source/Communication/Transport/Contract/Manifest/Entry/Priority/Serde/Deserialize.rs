//! # Transport::Manifest::Entry::Priority::Serde::Deserialize: deserialize a priority lane from its declared name

/// Deserialize a priority lane from its declared name.
pub fn Fn<'de, D>(State: D) -> Result<Priority::ChannelPriorityEnum, D::Error>
where
	D: Deserializer<'de>, {
	let Raw = String::deserialize(State)?;

	super::super::FromName::Fn(&Raw).ok_or_else(|| {
		serde::de::Error::unknown_variant(&Raw, &["High", "Normal", "Low"])
	})
}

use serde::{Deserialize, Deserializer};

use crate::IPC::Channel::Priority;
