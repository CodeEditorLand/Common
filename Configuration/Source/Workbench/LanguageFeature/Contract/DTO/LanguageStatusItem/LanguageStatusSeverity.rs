//! # LanguageFeature::DTO::LanguageStatusItem::LanguageStatusSeverity: severity of a language status item
//!
//! ## Contract
//!
//! - `LanguageStatusItemLanguageStatusSeverity`: fixed discriminant enum
//!   mirroring VS Code's `LanguageStatusSeverity` (`Information = 0`, `Warning
//!   = 1`, `Error = 2`).
//! - `MUST NOT` renumber the discriminants: Cocoon reads them as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).

/// The severity of a language status item.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LanguageStatusItemLanguageStatusSeverity {
	/// Informational.
	Information = 0,

	/// A warning.
	Warning = 1,

	/// An error.
	Error = 2,
}

use serde::{Deserialize, Serialize};
