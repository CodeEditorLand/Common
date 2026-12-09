//! # Transport::Retry::Decision: may this failure be replayed?
//!
//! ## What this is
//!
//! The conditional retry decision: operation effect, commit knowledge and the
//! failure class together decide whether a retry is safe.
//!
//! ## Why it exists
//!
//! A transport error class alone cannot justify a replay. `Timeout` and
//! `RemoteError` are both "retryable" as transport failures, but a timed-out
//! write may have committed at the far end: replaying it applies the mutation
//! twice. The decision therefore separates three answers - retry, do not
//! retry, and unresolved - and never guesses the third one into the first.
//!
//! ## What it refuses
//!
//! - A replay of a mutating operation whose commit state is unknown.
//! - A replay of any operation whose failure class is not retryable.
//! - An inferred effect: an operation that has not declared its effect is
//!   `Unknown`, and an unknown effect never retries automatically.
//!
//! Exports: `Enum`, `Fn`.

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
mod Tests {

	use super::{Commit, Effect, Enum, Fn};

	#[test]
	fn NonRetryableFailureIsNeverReplayed() {
		for Effect in [Effect::Enum::ReadOnly, Effect::Enum::Mutating] {
			assert_eq!(
				Fn(Effect, Commit::Enum::NotStarted, false),
				Enum::DoNotRetry
			);
		}
	}

	#[test]
	fn AReadIsReplayable() {
		assert_eq!(
			Fn(Effect::Enum::ReadOnly, Commit::Enum::Unknown, true),
			Enum::Retry
		);
	}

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
