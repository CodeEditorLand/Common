//! # UserInterface::DTO::Severity DTO
//!
//! ## What this is
//!
//! The severity enum for a user-facing message (`Info`, `Warning`, `Error`),
//! which controls the notification's icon and colour.
//!
//! ## What it refuses
//!
//! - Nothing at this level: serde rejects any value other than the three named
//!   variants.

use serde::{Deserialize, Serialize};

/// An enum representing the severity of a message to be shown to the user.
/// This controls the visual style (e.g., icon, color) of the notification.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {
	Info,

	Warning,

	Error,
}
