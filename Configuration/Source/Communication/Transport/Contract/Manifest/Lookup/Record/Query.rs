//! # Transport::Manifest::Lookup::Record::Query: id lookups by entry, channel and numeric channel id

/// Find an entry by its id.
pub mod Entry;

/// Find a channel by its id.
pub mod Channel;

/// Find a channel by its non-zero numeric id.
pub mod ChannelByNumericID;
