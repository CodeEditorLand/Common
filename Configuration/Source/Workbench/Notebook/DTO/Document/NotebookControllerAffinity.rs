//! # Notebook::DTO::Document::NotebookControllerAffinity: The affinity a notebook controller has for a notebook

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The affinity a notebook controller has for a notebook.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Enum {
	/// The default affinity.
	Default = 1,

	/// The preferred affinity.
	Preferred = 2,
}
