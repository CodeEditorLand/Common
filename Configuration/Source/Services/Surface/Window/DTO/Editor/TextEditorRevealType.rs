//! # Window::DTO::Editor::TextEditorRevealType: How a range is revealed in a text editor

/// How a range is revealed in a text editor.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EditorTextEditorRevealType {

	/// The default reveal behaviour.
	Default = 0,

	/// Reveal in the centre.
	InCenter = 1,

	/// Reveal in the centre if outside the viewport.
	InCenterIfOutsideViewport = 2,

	/// Reveal at the top.
	AtTop = 3,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
