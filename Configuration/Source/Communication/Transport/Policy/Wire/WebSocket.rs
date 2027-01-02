//! # Transport::Policy::Wire::WebSocket: the WebSocket request and response field names
//!
//! ## Contract
//!
//! - One leaf per authored WebSocket request, response or error field name.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// WebSocket request correlation field
#[path = "WebSocket/IDField.rs"]
pub mod IDField;

/// WebSocket request method field
#[path = "WebSocket/MethodField.rs"]
pub mod MethodField;

/// WebSocket request parameters field
#[path = "WebSocket/ParametersField.rs"]
pub mod ParametersField;

/// WebSocket response result field
#[path = "WebSocket/ResultField.rs"]
pub mod ResultField;

/// WebSocket response error field
#[path = "WebSocket/ErrorField.rs"]
pub mod ErrorField;
