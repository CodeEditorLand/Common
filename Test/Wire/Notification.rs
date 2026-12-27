//! # Common::Test::Wire::Notification: message/notification option shapes
//!
//! ## Contract
//!
//! - `Message_Options_Serialize_CamelCase`: every option serializes under its
//!   camelCase wire name, including `useCustom` and `notificationId`.
//! - `Message_Historic_Shape_And_Hints_Round_Trip`: default options are `{}`,
//!   historic fields serialize exactly as before, and ext-host hints are
//!   additive.
//! - `Message_Malformed_Hints_Are_Refused`: wrong types for `useCustom` and
//!   `notificationId` are refused rather than coerced.

#[path = "Notification/Message_Options_Serialize_CamelCase.rs"]
pub mod Message_Options_Serialize_CamelCase;

#[path = "Notification/Message_Historic_Shape_And_Hints_Round_Trip.rs"]
pub mod Message_Historic_Shape_And_Hints_Round_Trip;

#[path = "Notification/Message_Malformed_Hints_Are_Refused.rs"]
pub mod Message_Malformed_Hints_Are_Refused;
