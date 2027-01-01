//! # Environment::Values::DTO::UIKind: The kind of UI the extension host runs in

/// The kind of UI the extension host runs in.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DTOUIKind {

	/// A desktop window.
	Desktop = 1,

	/// A web browser.
	Web = 2,
}

use serde::{Deserialize, Serialize};
