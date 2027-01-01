//! # Transport::Retry::Decision: may this failure be replayed?
//!
//! ## Contract
//!
//! - `Decide::Fn(Effect, Commit, Retryable) -> Enum`: returns `DoNotRetry` when
//!   `Retryable` is `false`; otherwise `ReadOnly` retries, `Mutating` retries
//!   only when `Commit` is `NotStarted`, returns `DoNotRetry` when `Committed`
//!   and `Unresolved` when `Unknown`, and an `Unknown` effect is `Unresolved`.
//! - `MUST NOT` return `Retry` for a mutating operation whose commit state is
//!   `Unknown` (mechanism: `match`).
//! - `MUST NOT` return `Retry` for any failure whose transport classification
//!   is not retryable (mechanism: early `if !Retryable`).
//! - Refuses an undeclared effect: `Effect::DecisionEffectEnum::Unknown` never retries
//!   automatically (mechanism: `match` arm returning `Unresolved`).
//! - The flat `Decision::Fn` alias keeps direct callers working.
//!
//! ## Limits
//!
//! - Does not reconcile an `Unresolved` outcome; the caller must decide.
//! - Does not count attempts or compute delays; `Configuration` owns timings.
//!
//! Because: a transport error class alone cannot justify a replay - a
//! timed-out write may have committed at the far end.

/// What an operation does to the resource it names.
pub mod Effect;

/// What is known about whether the operation reached the resource.
pub mod Commit;

/// The retry verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryDecisionEnum {

	/// Replay the operation.
	Retry,

	/// Do not replay; report the failure.
	DoNotRetry,

	/// The outcome is uncertain and a replay is unsafe. The caller must
	/// reconcile before deciding.
	Unresolved,
}

/// Decide whether one failure may be replayed.
mod Decide;

/// Replay verdict tests.
#[cfg(test)]
mod Test;

pub use Decide::Fn;
