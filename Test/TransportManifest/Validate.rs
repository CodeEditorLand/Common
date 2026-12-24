//! # Common::Test::TransportManifest::Validate: collection and manifest validation tests

/// Collection validation refuses duplicate entry ids, channel ids and non-zero
/// numeric channel ids.
mod Validate_Collections_Refuse_Duplicates;

/// The manifest check resolves every entry `ChannelId` to a channel row.
mod Validate_Manifest_Resolves_Channel_Ids;
