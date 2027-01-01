//! # Agent::Directory::Type::Extra: One path Land adds beside the upstream fact rows

/// One path Land adds beside the upstream fact rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeExtra {
	/// The home-relative path.
	pub Path: &'static str,

	/// The environment variable that switches the row off; empty for none.
	pub Toggle: &'static str,
}
