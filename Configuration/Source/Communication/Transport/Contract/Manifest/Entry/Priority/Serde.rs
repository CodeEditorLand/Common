//! # Transport::Manifest::Entry::Priority::Serde: serde adapter for IPC::Channel::Priority::ChannelPriorityEnum

/// Serialize a priority lane by its declared name.
pub mod Serialize;

/// Deserialize a priority lane from its declared name.
pub mod Deserialize;

pub use Deserialize::Fn as deserialize;

pub use Serialize::Fn as serialize;
