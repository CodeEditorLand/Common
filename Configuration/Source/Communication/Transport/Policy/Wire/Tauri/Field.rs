//! # Transport::Policy::Wire::Tauri::Field: the Tauri request and cancel envelope field names
//!
//! ## Contract
//!
//! - `Request`: the Tauri request field names.
//! - `Cancel`: the Tauri cancel envelope field names.
//!
//! ## Limits
//!
//! - String constants only; adapters own framing and serialization.

/// the Tauri request field names
#[path = "Field/Request.rs"]
pub mod Request;

/// the Tauri cancel envelope field names
#[path = "Field/Cancel.rs"]
pub mod Cancel;
