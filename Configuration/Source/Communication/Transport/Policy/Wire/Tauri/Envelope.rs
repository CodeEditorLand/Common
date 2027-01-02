//! # Transport::Policy::Wire::Tauri::Envelope: the Tauri cancel envelope scalar spellings
//!
//! ## Contract
//!
//! - One leaf per authored Tauri cancel envelope channel, kind and type value.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// tombstone registry channel stamped on a Wind cancel envelope
#[path = "Envelope/CancelChannel.rs"]
pub mod CancelChannel;

/// cancel envelope kind
#[path = "Envelope/CancelKind.rs"]
pub mod CancelKind;

/// cancel envelope type
#[path = "Envelope/CancelType.rs"]
pub mod CancelType;
