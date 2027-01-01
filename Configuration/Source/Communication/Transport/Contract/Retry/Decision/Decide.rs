//! # Transport::Retry::Decision::Decide: decide whether one failure may be replayed

/// Decide whether one failure may be replayed.
///
/// `Retryable` is the transport-level classification (see
/// `Strategy::Code::IsRetryable`). It is necessary but not sufficient.
pub fn Fn(
	Effect: super::Effect::DecisionEffectEnum,

	Commit: super::Commit::DecisionCommit,

	Retryable: bool,
) -> super::RetryDecisionEnum {
	if !Retryable {
		return super::RetryDecisionEnum::DoNotRetry;
	}

	match Effect {
		// A read has no commit to duplicate.
		super::Effect::DecisionEffectEnum::ReadOnly => {
			super::RetryDecisionEnum::Retry
		},

		super::Effect::DecisionEffectEnum::Mutating => {
			match Commit {
				// The request never landed, so replaying cannot duplicate it.
				super::Commit::DecisionCommit::NotStarted => {
					super::RetryDecisionEnum::Retry
				},

				// The change already happened; a replay would apply it twice.
				super::Commit::DecisionCommit::Committed => {
					super::RetryDecisionEnum::DoNotRetry
				},

				// A timeout is not proof that the change did not happen.
				super::Commit::DecisionCommit::Unknown => {
					super::RetryDecisionEnum::Unresolved
				},
			}
		},

		// An undeclared effect is not a licence to replay.
		super::Effect::DecisionEffectEnum::Unknown => {
			super::RetryDecisionEnum::Unresolved
		},
	}
}
