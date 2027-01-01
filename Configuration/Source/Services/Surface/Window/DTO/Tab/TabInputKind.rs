//! # Window::DTO::Tab::TabInputKind: The kind of a tab's input, matching VS Code's `TabInputKind`

/// The kind of a tab's input, matching VS Code's `TabInputKind`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TabTabInputKind {

	/// No recognised input.
	UnknownInput = 0,

	/// A plain text editor.
	TextInput = 1,

	/// A text diff editor.
	TextDiffInput = 2,

	/// A text merge editor.
	TextMergeInput = 3,

	/// A notebook editor.
	NotebookInput = 4,

	/// A notebook diff editor.
	NotebookDiffInput = 5,

	/// A custom editor.
	CustomEditorInput = 6,

	/// A webview editor.
	WebviewEditorInput = 7,

	/// A terminal editor.
	TerminalEditorInput = 8,

	/// An interactive window editor.
	InteractiveEditorInput = 9,

	/// A chat editor.
	ChatEditorInput = 10,

	/// A multi-diff editor.
	MultiDiffInput = 11,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
