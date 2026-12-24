//! # Common::Test::TransportManifest::Validate: collection and manifest validation tests

/// Collection validation refuses duplicate entry ids, channel ids and non-zero
/// numeric channel ids.
#[path = "Validate/Validate_Collections_Refuse_Duplicates.rs"]
mod Validate_Collections_Refuse_Duplicates;

/// The manifest check resolves every entry `ChannelId` to a channel row.
#[path = "Validate/Validate_Manifest_Resolves_Channel_Ids.rs"]
mod Validate_Manifest_Resolves_Channel_Ids;
