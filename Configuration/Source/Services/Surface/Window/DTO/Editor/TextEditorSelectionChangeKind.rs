//! # Window::DTO::Editor::TextEditorSelectionChangeKind: What caused a text-editor selection change

/// What caused a text-editor selection change.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EditorTextEditorSelectionChangeKind {

	/// A keyboard action.
	Keyboard = 1,

	/// A mouse action.
	Mouse = 2,

	/// A command.
	Command = 3,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
