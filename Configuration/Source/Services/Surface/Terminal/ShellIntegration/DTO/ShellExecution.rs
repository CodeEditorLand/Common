//! # Terminal::ShellIntegration::DTO::ShellExecution: One shell execution command line

/// One shell execution command line.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DTOShellExecution {
	/// The full command line.
	pub CommandLine: String,

	/// The command name, when detected.
	pub Command: Option<String>,

	/// The command's arguments, when detected.
	pub Args: Vec<String>,

	/// The command's working directory.
	#[serde(rename = "cwd")]
	pub CWD: Option<String>,
}

use serde::{Deserialize, Serialize};
