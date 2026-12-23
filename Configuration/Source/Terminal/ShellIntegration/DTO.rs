//! # Terminal::ShellIntegration::DTO: shell-integration data transfer objects
//!
//! ## Contract
//!
//! - `TerminalShellType`: fixed discriminant enum mirroring VS Code's
//!   `TerminalShellType`.
//! - `ShellIntegration`: serializable shell-integration state, fields
//!   serialised `camelCase`.
//! - `ShellExecution`: one executed command line with its optional command,
//!   arguments and working directory.
//! - `MUST NOT` renumber `TerminalShellType`: Cocoon reads the discriminant as
//!   a wire contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate command lines or parse them into command and arguments:
//!   `Command` and `Args` stay optional/opaque.
//! - Does not model execution events; they cross the Sky event channel.

use serde::{Deserialize, Serialize};

/// The shell type a terminal runs.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TerminalShellType {
	/// Unknown shell.
	Unknown = 0,

	/// Bash.
	Bash = 1,

	/// Fish.
	Fish = 2,

	/// PowerShell.
	PowerShell = 3,

	/// Zsh.
	Zsh = 4,
}

/// One terminal's shell-integration state.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShellIntegration {
	/// The shell's current working directory.
	pub Cwd:Option<String>,

	/// Whether the shell integration is trusted.
	pub IsTrusted:bool,

	/// Whether the shell supports rich command detection.
	pub HasRichCommandDetection:bool,

	/// The shell type.
	pub ShellType:Option<TerminalShellType>,
}

/// One shell execution command line.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShellExecution {
	/// The full command line.
	pub CommandLine:String,

	/// The command name, when detected.
	pub Command:Option<String>,

	/// The command's arguments, when detected.
	pub Args:Vec<String>,

	/// The command's working directory.
	pub Cwd:Option<String>,
}
