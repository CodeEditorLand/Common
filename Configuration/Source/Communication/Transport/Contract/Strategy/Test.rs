//! # Transport::Strategy::Test: error codes and metrics
//!
//! ## Contract
//!
//! - Proves `ConnectionFailed`, `Timeout` and `RateLimited` are retryable while
//!   `InvalidRequest` and `NotFound` are not, and pins the recommended delays
//!   (1000, 500, 2000 ms; 0 for non-retryable).
//! - `MUST NOT` return a nonzero delay for a non-retryable code.
//!
//! ## Limits
//!
//! - Test-only; it covers `Code::StrategyCodeEnum` predicates, not metrics
//!   recording.
//! - Test identities: `TestRetryableErrorCodes`, `TestErrorRecommendedDelays`.

mod TestRetryableErrorCodes;

mod TestErrorRecommendedDelays;
