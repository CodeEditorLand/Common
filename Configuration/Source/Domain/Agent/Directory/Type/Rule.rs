//! # Agent::Directory::Type::Rule: One safeguard rule for a family and source pair

/// One safeguard rule for a family and source pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeRuleRow {
	/// The upstream declaring array name.
	pub Family: &'static str,

	/// The upstream `PromptFileSource` member.
	pub Source: &'static str,

	/// Whether Mountain ensures the directory exists at startup.
	pub Create: bool,

	/// The environment variable that switches creation off; empty for none.
	pub Toggle: &'static str,
}
