//! # Transport::Manifest::Lookup::Record::Filter: filtered entry and channel lists

/// Entries of one kind, in declaration order.
pub mod EntriesByKind;

/// Entries owned by one plane, in declaration order.
pub mod EntriesByOwner;

/// Entries in one scheduler lane, in declaration order.
pub mod EntriesByPriority;

/// Entries whose primary wire is a given wire, in declaration order.
pub mod EntriesByWire;

/// Entries bound to a channel id, in declaration order.
pub mod EntriesForChannel;

/// Channels carried by a wire, in declaration order.
pub mod ChannelsByWire;

/// The first channel whose `Methods` names a method.
pub mod ChannelForMethod;
