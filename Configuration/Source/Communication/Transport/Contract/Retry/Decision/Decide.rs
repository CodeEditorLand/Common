//! # Transport::Retry::Decision::Decide: decide whether one failure may be replayed

/// Decide whether one failure may be replayed.
///
/// `Retryable` is the transport-level classification (see
/// `Strategy::Code::IsRetryable`). It is necessary but not sufficient.
pub fn Fn(
	Effect:super::Effect::Enum,

	Commit:super::Commit::Enum,

	Retryable:bool,
) -> super::Enum {

	if !Retryable {
		return super::Enum::DoNotRetry;
	}

	match Effect {
		// A read has no commit to duplicate.
		super::Effect::Enum::ReadOnly => super::Enum::Retry,

		super::Effect::Enum::Mutating => {
			match Commit {
				// The request never landed, so replaying cannot duplicate it.
				super::Commit::Enum::NotStarted => super::Enum::Retry,

				// The change already happened; a replay would apply it twice.
				super::Commit::Enum::Committed => super::Enum::DoNotRetry,

				// A timeout is not proof that the change did not happen.
				super::Commit::Enum::Unknown => super::Enum::Unresolved,
			}
		},

		// An undeclared effect is not a licence to replay.
		super::Effect::Enum::Unknown => super::Enum::Unresolved,
	}
}
