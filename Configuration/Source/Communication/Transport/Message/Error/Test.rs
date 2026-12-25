//! # Transport::Error::Test: construction, context and rendering
//!
//! ## Contract
//!
//! - Proves `Connection` sets the code and message, builder setters record
//!   fields, retryability delegates to the code, and `FullMessage` renders
//!   method, correlation id and transport kind.
//!
//! ## Limits
//!
//! - Test-only; it asserts no transport behaviour.

mod TestTransportErrorConstruction;

mod TestErrorContext;

mod TestErrorIsRetryable;

mod TestErrorFullMessage;
