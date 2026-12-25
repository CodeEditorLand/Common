//! # Transport::Retry::Decision::Test: replay verdicts
//!
//! ## Contract
//!
//! - Proves non-retryable failures never replay, reads replay, unstarted
//!   mutations replay, committed mutations do not, and uncertain mutations or
//!   unknown effects are `Unresolved`.
//!
//! ## Limits
//!
//! - Test-only; it asserts no attempt timing.

mod NonRetryableFailureIsNeverReplayed;

mod AReadIsReplayable;

mod AnUnstartedMutationIsReplayable;

mod ACommittedMutationIsNotReplayed;

mod AnUncertainMutationIsUnresolved;

mod AnUnknownEffectIsUnresolved;
