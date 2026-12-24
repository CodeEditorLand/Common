//! # Common::Test::TransportManifest::Entry: entry row serde, validation and shape tests

/// The full entry row round-trips through serde with the declared spellings.
mod Entry_Serde_Round_Trips;

/// The priority lane serializes by name and an unknown lane name is refused.
mod Priority_Spellings_Round_Trip;

/// A valid request, channel-call and event row all validate.
mod Entry_Validate_Accepts_Valid_Rows;

/// Empty, padded or whitespace-bearing ids are refused.
mod Entry_Refuses_Bad_Identity;

/// The primary wire and the transports list must agree.
mod Entry_Refuses_Bad_Transports;

/// Kind, direction and channel binding must agree.
mod Entry_Refuses_Kind_Direction_Mismatch;

/// Malformed shape, proxy, handler, effect-claim, channel-id and cancellation
/// values are refused.
mod Entry_Refuses_Malformed_Refs;

/// `ShapeRef::None` is the default shape and validates.
mod Shape_None_Is_Default;
