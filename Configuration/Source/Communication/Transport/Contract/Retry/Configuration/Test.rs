//! # Transport::Retry::Configuration::Test: projection and defaults
//!
//! ## Contract
//!
//! - Proves `From<&Config::MessageConfiguration>` projects every field and
//!   `Default` agrees with the shared configuration's defaults; `Validate`
//!   accepts the defaults and refuses zero attempts, zero delays and a maximum
//!   below the base delay.
//!
//! ## Limits
//!
//! - Test-only; it asserts no retry scheduling.

mod ProjectsTheSharedConfiguration;

mod DefaultsAgreeWithTheSharedDefaults;

mod InvalidTimingsAreRefused;
