//! # Notebook::DTO::Document::NotebookControllerAffinity: The affinity a notebook controller has for a notebook

/// The affinity a notebook controller has for a notebook.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DocumentNotebookControllerAffinity {

	/// The default affinity.
	Default = 1,

	/// The preferred affinity.
	Preferred = 2,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
