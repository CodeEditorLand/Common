//! # Decoration::DTO: file-decoration data transfer objects
//!
//! ## Contract
//!
//! - `FileDecoration`: serializable decoration carrier with the badge,
//!   tooltip, colour and propagation flag, fields serialised `camelCase`.
//! - `MUST` keep the badge a short string and the colour a theme-colour
//!   identifier (mechanism: field documentation).
//! - `MUST NOT` validate the theme-colour identifier: the workbench resolves
//!   it.
//!
//! ## Limits
//!
//! - Does not resolve theme colours or render badges: the workbench owns
//!   both.

use serde::{Deserialize, Serialize};

/// One file decoration.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FileDecoration {
	/// A short badge string (typically one or two characters).
	pub Badge:Option<String>,

	/// The tooltip text.
	pub Tooltip:Option<String>,

	/// The theme-colour identifier.
	pub Color:Option<String>,

	/// Whether the decoration propagates to child resources.
	pub Propagate:Option<bool>,
}
