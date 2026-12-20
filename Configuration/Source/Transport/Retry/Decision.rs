//! # Transport::Retry::Decision: may this failure be replayed?
//!
//! ## Contract
//!
//! - `Fn(Effect, Commit, Retryable) -> Enum`: returns `DoNotRetry` when
//!   `Retryable` is `false`; otherwise `ReadOnly` retries, `Mutating` retries
//!   only when `Commit` is `NotStarted`, returns `DoNotRetry` when `Committed`
//!   and `Unresolved` when `Unknown`, and an `Unknown` effect is `Unresolved`.
//! - `MUST NOT` return `Retry` for a mutating operation whose commit state is
//!   `Unknown` (mechanism: `match`).
//! - `MUST NOT` return `Retry` for any failure whose transport classification
//!   is not retryable (mechanism: early `if !Retryable`).
//! - Refuses an undeclared effect: `Effect::Enum::Unknown` never retries
//!   automatically (mechanism: `match` arm returning `Unresolved`).
//!
//! ## Limits
//!
//! - Does not reconcile an `Unresolved` outcome; the caller must decide.
//! - Does not count attempts or compute delays; `Configuration` owns timings.
//!
//! Because: a transport error class alone cannot justify a replay - a
//! timed-out write may have committed at the far end.

/// What an operation does to the resource it names.
pub mod Effect {
	/// The operation observes state and does not change it.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Enum {
		/// A read: repeating it is safe.
		ReadOnly,

		/// A write, create, delete or other mutation.
		Mutating,

		/// The operation has not declared its effect.
		Unknown,
	}
}

/// What is known about whether the operation reached the resource.
pub mod Commit {
	/// How far the operation got before the failure.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Enum {
		/// The request never reached the resource.
		NotStarted,

		/// The resource applied the change.
		Committed,

		/// The outcome cannot be established from the failure.
		Unknown,
	}
}

/// The retry verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// Replay the operation.
	Retry,

	/// Do not replay; report the failure.
	DoNotRetry,

	/// The outcome is uncertain and a replay is unsafe. The caller must
	/// reconcile before deciding.
	Unresolved,
}

/// Decide whether one failure may be replayed.
///
/// `Retryable` is the transport-level classification (see
/// `Strategy::Code::IsRetryable`). It is necessary but not sufficient.
pub fn Fn(Effect:Effect::Enum, Commit:Commit::Enum, Retryable:bool) -> Enum {

	if !Retryable {
		return Enum::DoNotRetry;
	}

	match Effect {
		// A read has no commit to duplicate.
		Effect::Enum::ReadOnly => Enum::Retry,

		Effect::Enum::Mutating => {
			match Commit {
				// The request never landed, so replaying cannot duplicate it.
				Commit::Enum::NotStarted => Enum::Retry,

				// The change already happened; a replay would apply it twice.
				Commit::Enum::Committed => Enum::DoNotRetry,

				// A timeout is not proof that the change did not happen.
				Commit::Enum::Unknown => Enum::Unresolved,
			}
		},

		// An undeclared effect is not a licence to replay.
		Effect::Enum::Unknown => Enum::Unresolved,
	}
}

#[cfg(test)]
mod Test {
	//! # Transport::Retry::Decision::Test: replay verdicts
	//!
	//! ## Contract
	//!
	//! - Proves non-retryable failures never replay, reads replay, unstarted
	//!   mutations replay, committed mutations do not, and uncertain mutations
	//!   or unknown effects are `Unresolved`.
	//!
	//! ## Limits
	//!
	//! - Test-only; it asserts no attempt timing.

	use super::{Commit, Effect, Enum, Fn};

	/// A non-retryable failure class is refused before effect is considered.
	#[test]
	fn NonRetryableFailureIsNeverReplayed() {
		for Effect in [Effect::Enum::ReadOnly, Effect::Enum::Mutating] {
			assert_eq!(
				Fn(Effect, Commit::Enum::NotStarted, false),

				Enum::DoNotRetry
			);
		}
	}

	/// A read has no commit to duplicate, so it retries whatever the commit
	/// state.
	#[test]
	fn AReadIsReplayable() {
		assert_eq!(
			Fn(Effect::Enum::ReadOnly, Commit::Enum::Unknown, true),

			Enum::Retry
		);
	}

	/// A mutation that never reached the resource can be replayed safely.
	#[test]
	fn AnUnstartedMutationIsReplayable() {
		assert_eq!(
			Fn(Effect::Enum::Mutating, Commit::Enum::NotStarted, true),

			Enum::Retry
		);
	}

	/// The witness case: a write that committed and then lost its reply must
	/// not be applied again.
	#[test]
	fn ACommittedMutationIsNotReplayed() {
		assert_eq!(
			Fn(Effect::Enum::Mutating, Commit::Enum::Committed, true),

			Enum::DoNotRetry
		);
	}

	/// A timeout after an uncertain write is unresolved, not retryable.
	#[test]
	fn AnUncertainMutationIsUnresolved() {
		assert_eq!(
			Fn(Effect::Enum::Mutating, Commit::Enum::Unknown, true),

			Enum::Unresolved
		);
	}

	/// An undeclared effect is unresolved for every commit state.
	#[test]
	fn AnUnknownEffectIsUnresolved() {
		for Commit in [
			Commit::Enum::NotStarted,

			Commit::Enum::Committed,

			Commit::Enum::Unknown,
		] {
			assert_eq!(
				Fn(Effect::Enum::Unknown, Commit, true),

				Enum::Unresolved
			);
		}
	}
}
