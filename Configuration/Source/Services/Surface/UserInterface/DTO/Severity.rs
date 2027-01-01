//! # UserInterface::DTO::Severity: the severity of a user-facing message
//!
//! ## Contract
//!
//! - `DTOSeverityEnum` declares three severities: `Info`, `Warning` and
//!   `Error`.
//! - `MUST` serialize each variant by its own name: no `rename` or `rename_all`
//!   attribute applies.
//! - Refuses any other value on deserialization (mechanism: derived
//!   `Deserialize`).
//!
//! ## Limits
//!
//! - Does not choose an icon or colour: the UI provider maps the severity to
//!   its presentation.

/// The severity of a message shown to the user; controls the notification's
/// visual style (e.g., icon, color).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DTOSeverityEnum {
	/// An informational message.
	Info,

	/// A warning message.
	Warning,

	/// An error message.
	Error,
}

use serde::{Deserialize, Serialize};
