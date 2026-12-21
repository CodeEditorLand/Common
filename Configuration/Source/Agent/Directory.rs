//! # Common::Agent::Directory: the agent and prompt paths VS Code probes
//!
//! ## Contract
//!
//! - `Scope`: where a row is rooted; `Home` is the user's home directory.
//! - `Entry`: one path: `Path` (relative directory or file), `Scope`, `Create`
//!   (Mountain ensures the directory exists at startup), `Benign` (the
//!   substring an `ENOENT` probe on it is recognised by; empty when the row is
//!   not a benign probe) and `Toggle` (the environment variable that switches
//!   the row; empty when the row has no switch).
//! - `Table`: the closed set of agent and prompt paths, one row per path.
//! - `Enabled(Row) -> bool`: `false` when the row names a `Toggle` variable
//!   whose value is `0`, `false`, `off` or `no` (case-insensitive); `true`
//!   otherwise, including when the variable is absent.
//! - `Creatable() -> Vec<&'static Entry>`: the `Home` rows with `Create` that
//!   are enabled, in table order (the startup directories).
//! - `Benign() -> impl Iterator<Item = &'static str>`: the non-empty `Benign`
//!   substrings, in table order (the `ENOENT` classifier's agent family).
//! - `MUST` one row per path (mechanism: `tests::TableIsUnique`).
//!
//! ## Limits
//!
//! - Does not check that a path exists or is readable.
//! - Does not enumerate every probe the editor makes; the non-agent editor,
//!   storage and external-editor substrings stay in
//!   `Mountain::IPC::DevLog::IsBenignEnoent`.
//! - Does not read the environment when `Toggle` is empty.
//!
//! Because: the startup directory list and the benign-`ENOENT` classifier
//! both name `.claude/agents`, `.copilot/agents` and their siblings; one
//! table derives both and each row is switchable with one variable.

/// Where a row is rooted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
	/// Under the user's home directory.
	Home,
}

/// One agent or prompt path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
	/// The relative directory or file path.
	pub Path:&'static str,

	/// Where the path is rooted.
	pub Scope:Scope,

	/// Whether Mountain ensures the directory exists at startup.
	pub Create:bool,

	/// The substring an `ENOENT` probe on this path is recognised by; empty
	/// when the path is not a benign probe.
	pub Benign:&'static str,

	/// The environment variable that switches this row off; empty when the
	/// row has no switch.
	pub Toggle:&'static str,
}

/// The agent and prompt paths, in table order.
pub const Table:&[Entry] = &[
	Entry {
		Path:".claude/agents",

		Scope:Scope::Home,

		Create:true,

		Benign:".claude/agents",

		Toggle:"AgentClaude",
	},
	Entry {
		Path:".claude",

		Scope:Scope::Home,

		Create:false,

		Benign:"/.claude",

		Toggle:"AgentClaude",
	},
	Entry {
		Path:".claude/settings.json",

		Scope:Scope::Home,

		Create:false,

		Benign:".claude/settings.json",

		Toggle:"AgentClaude",
	},
	Entry {
		Path:".claude/settings.local.json",

		Scope:Scope::Home,

		Create:false,

		Benign:".claude/settings.local.json",

		Toggle:"AgentClaude",
	},
	Entry {
		Path:".copilot/agents",

		Scope:Scope::Home,

		Create:true,

		Benign:".copilot/agents",

		Toggle:"AgentCopilot",
	},
	Entry {
		Path:".github/copilot",

		Scope:Scope::Home,

		Create:false,

		Benign:".github/copilot",

		Toggle:"AgentCopilot",
	},
	Entry {
		Path:".github/agents",

		Scope:Scope::Home,

		Create:false,

		Benign:".github/agents",

		Toggle:"AgentCopilot",
	},
	Entry {
		Path:".mcp.json",

		Scope:Scope::Home,

		Create:false,

		Benign:".mcp.json",

		Toggle:"AgentMCP",
	},
];

/// Whether one row is switched on.
///
/// A row with no `Toggle` is always on. A row whose variable is absent is on;
/// `0`, `false`, `off` and `no` (case-insensitive) switch it off.
pub fn Enabled(Row:&Entry) -> bool {
	if Row.Toggle.is_empty() {
		return true;
	}

	match std::env::var(Row.Toggle) {
		Ok(Value) => {
			!matches!(
				Value.to_ascii_lowercase().as_str(),
				"0" | "false" | "off" | "no"
			)
		},

		Err(_) => true,
	}
}

/// The startup directories: enabled `Home` rows with `Create`, in table
/// order.
pub fn Creatable() -> Vec<&'static Entry> {
	Table
		.iter()
		.filter(|Row| {
			matches!(Row.Scope, Scope::Home) && Row.Create && Enabled(Row)
		})
		.collect()
}

/// The benign-`ENOENT` substrings of the agent family, in table order.
pub fn Benign() -> impl Iterator<Item = &'static str> {
	Table.iter().map(|Row| Row.Benign).filter(|Each| !Each.is_empty())
}

#[cfg(test)]
mod tests {
	use super::{Enabled, Entry, Scope, Table};

	/// Every path has one row.
	#[test]
	fn TableIsUnique() {
		let mut Seen:Vec<&str> = Table.iter().map(|Row| Row.Path).collect();

		let Before = Seen.len();

		Seen.sort_unstable();

		Seen.dedup();

		assert_eq!(Seen.len(), Before, "every agent path has one row");
	}

	/// The two directories Mountain creates are present and benign.
	#[test]
	fn AgentsAreCreatedAndBenign() {
		let Claude = Table
			.iter()
			.find(|Row| Row.Path == ".claude/agents")
			.expect("the claude agents row exists");

		assert!(Claude.Create && Claude.Scope == Scope::Home);

		assert!(!Claude.Benign.is_empty());

		let Copilot = Table
			.iter()
			.find(|Row| Row.Path == ".copilot/agents")
			.expect("the copilot agents row exists");

		assert!(Copilot.Create && Copilot.Scope == Scope::Home);

		assert!(!Copilot.Benign.is_empty());
	}

	/// A row with no toggle is always enabled.
	#[test]
	fn EmptyToggleIsEnabled() {
		let Row = Entry {
			Path:"x",

			Scope:Scope::Home,

			Create:false,

			Benign:"",

			Toggle:"",
		};

		assert!(Enabled(&Row));
	}
}
