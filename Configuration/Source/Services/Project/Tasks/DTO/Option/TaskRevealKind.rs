//! # Tasks::DTO::Option::TaskRevealKind: How a task's terminal is revealed

/// How a task's terminal is revealed.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OptionTaskRevealKind {

	/// Always reveal the terminal.
	Always = 1,

	/// Reveal only when the task is silent.
	Silent = 2,

	/// Never reveal the terminal.
	Never = 3,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
