//! # Transport::Manifest::Entry::Policy::Cancellation::Operation: cancellation through a method

impl super::PolicyCancellationRow {
	/// Cancellation through `Method`.
	pub fn Operation(Method: impl Into<String>) -> Self {
		Self { Supported: true, Method: Method.into() }
	}
}
