//! # Transport::Policy::Wire::Tauri::Field::Cancel: the Tauri cancel envelope field names
//!
//! ## Contract
//!
//! - One leaf per authored Tauri cancel envelope field name.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// Tauri cancel envelope channel field
#[path = "Cancel/CancelChannelField.rs"]
pub mod CancelChannelField;

/// Tauri cancel envelope kind field
#[path = "Cancel/CancelKindField.rs"]
pub mod CancelKindField;

/// Tauri cancel envelope type field
#[path = "Cancel/CancelTypeField.rs"]
pub mod CancelTypeField;

/// Tauri cancel envelope correlation field
#[path = "Cancel/CancelCorrelationField.rs"]
pub mod CancelCorrelationField;

/// Tauri cancel envelope reason field
#[path = "Cancel/CancelReasonField.rs"]
pub mod CancelReasonField;
