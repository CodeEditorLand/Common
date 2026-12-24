//! # Common::Test::TransportManifest::Entry: entry row serde, validation and shape tests

/// The full entry row round-trips through serde with the declared spellings.
#[path = "Entry/Entry_Serde_Round_Trips.rs"]
mod Entry_Serde_Round_Trips;

/// The priority lane serializes by name and an unknown lane name is refused.
#[path = "Entry/Priority_Spellings_Round_Trip.rs"]
mod Priority_Spellings_Round_Trip;

/// A valid request, channel-call and event row all validate.
#[path = "Entry/Entry_Validate_Accepts_Valid_Rows.rs"]
mod Entry_Validate_Accepts_Valid_Rows;

/// Empty, padded or whitespace-bearing ids are refused.
#[path = "Entry/Entry_Refuses_Bad_Identity.rs"]
mod Entry_Refuses_Bad_Identity;

/// The primary wire and the transports list must agree.
#[path = "Entry/Entry_Refuses_Bad_Transports.rs"]
mod Entry_Refuses_Bad_Transports;

/// Kind, direction and channel binding must agree.
#[path = "Entry/Entry_Refuses_Kind_Direction_Mismatch.rs"]
mod Entry_Refuses_Kind_Direction_Mismatch;

/// Malformed shape, proxy, handler, effect-claim, channel-id and cancellation
/// values are refused.
#[path = "Entry/Entry_Refuses_Malformed_Refs.rs"]
mod Entry_Refuses_Malformed_Refs;

/// `ShapeRef::None` is the default shape and validates.
#[path = "Entry/Shape_None_Is_Default.rs"]
mod Shape_None_Is_Default;
