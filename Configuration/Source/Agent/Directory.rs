//! # Common::Agent::Directory: Land's policy for the prompt and agent paths
//!
//! ## Contract
//!
//! - `Rule`: one safeguard row: `Family` (the upstream declaring array, e.g.
//!   `DEFAULT_AGENT_SOURCE_FOLDERS`), `Source` (the upstream `PromptFileSource`
//!   member, e.g. `ClaudePersonal`), `Create` (Mountain ensures the directory
//!   exists at startup) and `Toggle` (the environment variable that switches
//!   creation off).
//! - `Extra`: one path Land adds beside the upstream fact rows: `Path` (the
//!   home-relative path) and `Toggle`.
//! - `Rules` and `Extras`: the only hand-authored rows in the family; the
//!   upstream paths themselves come from Rest's `promptLocations` fact (derived
//!   from `promptFileLocations.ts`), never from this file.
//! - `Enabled(Toggle) -> bool`: `false` when the named variable is `0`,
//!   `false`, `off` or `no` (case-insensitive); `true` when it is absent or any
//!   other value.
//! - `Create(Family, Source) -> (bool, &'static str)`: the matching rule's
//!   `Create` and `Toggle`, or `(false, "")` when no rule names the pair.
//! - `MUST NOT` name an upstream path in this file (mechanism: only policy
//!   rows; the paths live in the fact).
//!
//! ## Limits
//!
//! - Does not read the environment when `Toggle` is empty.
//! - Does not decide whether a row is benign: every prompt and agent path Rest
//!   infers is benign by construction.
//!
//! Because: the paths are upstream knowledge Rest infers at build time; what
//! Land does with them (create at startup, switch off) is the only thing this
//! file declares.

/// One prompt or agent path reflected from the upstream pointer file.
///
/// The single record type shared by Rest's collector and Maintain's build.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// The declaring family: the array name, or `Folder` for a constant.
	pub Family:String,

	/// The symbol: the constant name or `Array[index]`.
	pub Name:String,

	/// The resolved path string (e.g. `~/.claude/agents`, `.claude`).
	pub Path:String,

	/// The `PromptFileSource` member the row declares, or empty.
	pub Source:String,

	/// The `PromptsStorage` member the row declares, or empty.
	pub Storage:String,

	/// The upstream origin: `<Relative>:<line>`.
	pub Origin:String,
}

/// One safeguard rule for a family and source pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
	/// The upstream declaring array name.
	pub Family:&'static str,

	/// The upstream `PromptFileSource` member.
	pub Source:&'static str,

	/// Whether Mountain ensures the directory exists at startup.
	pub Create:bool,

	/// The environment variable that switches creation off; empty for none.
	pub Toggle:&'static str,
}

/// One path Land adds beside the upstream fact rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extra {
	/// The home-relative path.
	pub Path:&'static str,

	/// The environment variable that switches the row off; empty for none.
	pub Toggle:&'static str,
}

/// The upstream array that declares the default agent folders.
pub const Family_Agents:&str = "DEFAULT_AGENT_SOURCE_FOLDERS";

/// The toggle for the Claude agent rows.
pub const Toggle_Claude:&str = "AgentClaude";

/// The toggle for the Copilot agent rows.
pub const Toggle_Copilot:&str = "AgentCopilot";

/// The toggle for the `.mcp.json` row.
pub const Toggle_MCP:&str = "AgentMCP";

/// The origin label for the extra rows Land adds.
pub const Origin_Extras:&str = "Common::Agent::Directory::Extras";

/// The safeguard rules, keyed by the upstream family and source member.
pub const Rules:&[Rule] = &[
	Rule {
		Family:Family_Agents,

		Source:"ClaudePersonal",

		Create:true,

		Toggle:Toggle_Claude,
	},
	Rule {
		Family:Family_Agents,

		Source:"CopilotPersonal",

		Create:true,

		Toggle:Toggle_Copilot,
	},
];

/// The paths Land adds beside the upstream fact rows.
pub const Extras:&[Extra] = &[Extra { Path:".mcp.json", Toggle:Toggle_MCP }];

/// Whether a toggle variable leaves its row switched on.
pub fn Enabled(Toggle:&str) -> bool {
	if Toggle.is_empty() {
		return true;
	}

	match std::env::var(Toggle) {
		Ok(Value) => {
			!matches!(
				Value.to_ascii_lowercase().as_str(),
				"0" | "false" | "off" | "no"
			)
		},

		Err(_) => true,
	}
}

/// The matching rule's `Create` and `Toggle`, or `(false, "")`.
pub fn Create(Family:&str, Source:&str) -> (bool, &'static str) {
	match Rules
		.iter()
		.find(|Each| Each.Family == Family && Each.Source == Source)
	{
		Some(Each) => (Each.Create, Each.Toggle),

		None => (false, ""),
	}
}

#[cfg(test)]
mod tests {
	use super::{Create, Enabled, Rules};

	/// A row with no toggle is always enabled.
	#[test]
	fn EmptyToggleIsEnabled() {
		assert!(Enabled(""));
	}

	/// The two personal agent sources are created; a workspace source is not.
	#[test]
	fn PersonalAgentsAreCreated() {
		assert_eq!(
			Create("DEFAULT_AGENT_SOURCE_FOLDERS", "ClaudePersonal"),
			(true, "AgentClaude")
		);

		assert_eq!(
			Create("DEFAULT_AGENT_SOURCE_FOLDERS", "CopilotPersonal"),
			(true, "AgentCopilot")
		);

		assert_eq!(
			Create("DEFAULT_AGENT_SOURCE_FOLDERS", "GitHubWorkspace"),
			(false, "")
		);
	}

	/// Every rule names a family and a source.
	#[test]
	fn RulesAreComplete() {
		assert!(
			Rules
				.iter()
				.all(|Each| !Each.Family.is_empty() && !Each.Source.is_empty())
		);
	}
}
