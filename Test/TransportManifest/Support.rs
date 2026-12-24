//! # Common::Test::TransportManifest::Support: shared row fixtures

/// A valid request row used as the mutation base.
#[path = "Support/BaseEntry.rs"]
pub mod BaseEntry;

/// A valid channel-call row bound to the `configuration` channel.
#[path = "Support/ChannelEntry.rs"]
pub mod ChannelEntry;

/// A valid host-to-client event row.
#[path = "Support/EventEntry.rs"]
pub mod EventEntry;

/// A valid call-kind channel row.
#[path = "Support/BaseChannel.rs"]
pub mod BaseChannel;
