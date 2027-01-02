//! # Agent::Directory::Type::Row: One prompt or agent path reflected from the upstream pointer file

/// One prompt or agent path reflected from the upstream pointer file.
///
/// The single record type shared by Rest's collector and Maintain's build.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TypeRowRow {
	/// The declaring family: the array name, or `Folder` for a constant.
	pub Family: String,

	/// The symbol: the constant name or `Array[index]`.
	pub Name: String,

	/// The resolved path string (e.g. `~/.claude/agents`, `.claude`).
	pub Path: String,

	/// The `PromptFileSource` member the row declares, or empty.
	pub Source: String,

	/// The `PromptsStorage` member the row declares, or empty.
	pub Storage: String,

	/// The upstream origin: `<Relative>#<Family>.<Name>` (declaring file plus
	/// the declaration family and symbol; `<Name>` is a constant name or
	/// `<Family>[<index>]`).
	pub Origin: String,
}
