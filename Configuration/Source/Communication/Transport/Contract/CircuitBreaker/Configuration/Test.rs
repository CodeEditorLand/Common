//! # Transport::CircuitBreaker::Configuration::Test: projection, defaults and state machine
//!
//! ## Contract
//!
//! - `ProjectsTheSharedConfiguration`: the view projects the shared threshold
//!   and reset timeout and keeps the default success threshold.
//! - `DefaultsAgreeWithTheSharedDefaults`: the projected defaults equal
//!   `Struct::default` for threshold and reset timeout.
//! - `HalfOpenClosesAfterSuccessThreshold`: the breaker opens at
//!   `FailureThreshold`, allows a probe after `ResetTimeout` (half-open) and
//!   closes only after `SuccessThreshold` successful probes.

mod ProjectsTheSharedConfiguration;

mod DefaultsAgreeWithTheSharedDefaults;

mod HalfOpenClosesAfterSuccessThreshold;
