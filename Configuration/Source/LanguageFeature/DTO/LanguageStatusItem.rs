//! # LanguageFeature::DTO::LanguageStatusItem: language status item shape
//!
//! ## Contract
//!
//! - `LanguageStatusSeverity`: fixed discriminant enum mirroring VS Code's
//!   `LanguageStatusSeverity` (`Information = 0`, `Warning = 1`, `Error = 2`).
//! - `Struct`: the serializable state of one
//!   `languages.createLanguageStatusItem` item (`ID`, optional `Name`,
//!   `Selector`, `Severity`, `Text`, optional `Detail`, `Busy`, optional
//!   `Command` and optional `AccessibilityInformation`), fields serialised
//!   `camelCase`.
//! - `MUST NOT` renumber `LanguageStatusSeverity`: Cocoon reads the
//!   discriminant as a wire contract (mechanism: `#[repr(u8)]` and fixed
//!   assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate the selector, command or accessibility information: they
//!   stay opaque `Value`s because each has its own shape.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The severity of a language status item.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LanguageStatusSeverity {
	/// Informational.
	Information = 0,

	/// A warning.
	Warning = 1,

	/// An error.
	Error = 2,
}

/// One language status item.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The item's identifier.
	pub ID:String,

	/// The item's short display name.
	pub Name:Option<String>,

	/// The document selector that decides where the item shows.
	pub Selector:Value,

	/// The item's severity.
	pub Severity:LanguageStatusSeverity,

	/// The text shown for the item.
	pub Text:String,

	/// Optional human-readable details.
	pub Detail:Option<String>,

	/// Whether the item is shown as busy.
	pub Busy:bool,

	/// The command invoked when the item is selected.
	pub Command:Option<Value>,

	/// Accessibility information for the item.
	pub AccessibilityInformation:Option<Value>,
}
