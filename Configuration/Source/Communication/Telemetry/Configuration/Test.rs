//! # Telemetry::Configuration::Test: telemetry switch parsing tests
//!
//! ## Contract
//!
//! - `RecognisedTruths`: `true`, `1`, `on`, `yes` parse as `Some(true)`.
//! - `RecognisedFalsehoods`: `false`, `0`, `off`, `no` parse as `Some(false)`.
//! - `UnrecognisedIsNotConsent`: a typo, an empty string and an
//!   out-of-vocabulary number parse to `None`.

mod RecognisedTruths;

mod RecognisedFalsehoods;

mod UnrecognisedIsNotConsent;
