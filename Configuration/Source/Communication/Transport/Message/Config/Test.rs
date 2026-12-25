//! # Transport::Config::Test: transport configuration defaults, builder and retry delay
//!
//! ## Contract
//!
//! - `TestTransportConfigDefaults`, `TestTransportConfigBuilder`,
//!   `TestIsAllowed`, `TestEffectiveTimeout`, `TestEffectiveRetryDelay`,
//!   `JitterNeverExceedsTheCap`, `MaximumBelowBaseStillWins`: the defaults,
//!   builder, allowance checks and retry-delay cap behave as documented.

mod TestTransportConfigDefaults;

mod TestTransportConfigBuilder;

mod TestIsAllowed;

mod TestEffectiveTimeout;

mod TestEffectiveRetryDelay;

mod JitterNeverExceedsTheCap;

mod MaximumBelowBaseStillWins;
