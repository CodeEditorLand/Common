//! # Common::Test::TransportManifest::Wire: wire and plane round-trip tests

/// Every wire maps to the existing transport family and round-trips by name.
mod Wire_Maps_To_Transport_Type;

/// Every plane round-trips by name and an unknown plane is refused.
mod Plane_Round_Trips;
