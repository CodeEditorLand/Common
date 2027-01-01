//! # Transport::Retry::Decision::Commit: what is known about whether the operation reached the resource

/// How far the operation got before the failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionCommit {

	/// The request never reached the resource.
	NotStarted,

	/// The resource applied the change.
	Committed,

	/// The outcome cannot be established from the failure.
	Unknown,
}
