//! # Environment::Values::DTO::UiKind: The kind of UI the extension host runs in

use serde::{Deserialize, Serialize};

/// The kind of UI the extension host runs in.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Enum {
	/// A desktop window.
	Desktop = 1,

	/// A web browser.
	Web = 2,
}
