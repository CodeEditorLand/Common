//! # Terminal::ShellIntegration::DTO::ShellIntegration: One terminal's shell-integration state

/// One terminal's shell-integration state.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DTOShellIntegration {
	/// The shell's current working directory.
	#[serde(rename = "cwd")]
	pub CWD: Option<String>,

	/// Whether the shell integration is trusted.
	pub IsTrusted: bool,

	/// Whether the shell supports rich command detection.
	pub HasRichCommandDetection: bool,

	/// The shell type.
	pub ShellType: Option<super::TerminalShellType::DTOTerminalShellType>,
}

use serde::{Deserialize, Serialize};
