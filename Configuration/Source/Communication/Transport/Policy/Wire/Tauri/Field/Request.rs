//! # Transport::Policy::Wire::Tauri::Field::Request: the Tauri request field names
//!
//! ## Contract
//!
//! - One leaf per authored Tauri request envelope field name.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// Tauri request correlation field
#[path = "Request/CorrelationField.rs"]
pub mod CorrelationField;

/// Tauri request method field
#[path = "Request/MethodField.rs"]
pub mod MethodField;

/// Tauri request parameters field
#[path = "Request/ParametersField.rs"]
pub mod ParametersField;

/// Tauri optional origin field
#[path = "Request/OriginField.rs"]
pub mod OriginField;
