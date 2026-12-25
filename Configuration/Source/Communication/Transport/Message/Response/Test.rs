//! # Transport::Response::Test: construction and validation
//!
//! ## Contract
//!
//! - Proves `Success` and `Failure` set the success flag, correlation id and
//!   error as stated; `FromTransportError` copies the code and message;
//!   `Validate` accepts a valid reply and refuses an empty correlation id and a
//!   failure with no error.
//! - `MUST NOT` accept a failure without an error: the validation test pins
//!   `Err`.
//!
//! ## Limits
//!
//! - Test-only; it asserts no wire encoding or transport behaviour.
//! - Test identities: `TestUnifiedResponseSuccess`, `TestUnifiedResponseError`,
//!   `TestUnifiedResponseFromTransportError`, `TestResponseValidation`.

mod TestUnifiedResponseSuccess;

mod TestUnifiedResponseError;

mod TestUnifiedResponseFromTransportError;

mod TestResponseValidation;
