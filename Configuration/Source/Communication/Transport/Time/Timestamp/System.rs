//! # Transport::Timestamp::System: the system-clock generator
//!
//! ## Contract
//!
//! - `Struct::Now() -> Type` reads `Hosted::Time::Now_Micros::Fn()` and
//!   converts it to microseconds since the Unix epoch.
//! - Refuses a pre-epoch clock error by returning `0` (mechanism:
//!   `Hosted::Time` clamps pre-epoch readings to `0`).
//!
//! ## Limits
//!
//! - Follows the wall clock, so values are not guaranteed monotonic.
//! - Resolution is one microsecond; a value beyond `u64` microseconds would
//!   truncate in the cast.

/// Default timestamp generator using the system clock.
pub struct TimestampSystem;

mod ImplTrait;

use crate::Transport::Timestamp::Generator;
