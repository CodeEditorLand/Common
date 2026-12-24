//! # Terminal::ShellIntegration::DTO::TerminalShellType: The shell type a terminal runs

use serde::{Deserialize, Serialize};

/// The shell type a terminal runs.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Enum {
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
