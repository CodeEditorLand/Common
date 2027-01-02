//! # Transport::Policy::Wire: the authored Tauri and WebSocket command and field spellings
//!
//! ## Contract
//!
//! - `Tauri`: the invoke/receive commands, cancel envelope spellings and envelope
//!   field names.
//! - `WebSocket`: the request, response, result and error field names.
//!
//! ## Limits
//!
//! - String constants only; adapters own framing and serialization.

/// the Tauri invoke, cancel and field spellings
#[path = "Wire/Tauri.rs"]
pub mod Tauri;

/// the WebSocket request and response field names
#[path = "Wire/WebSocket.rs"]
pub mod WebSocket;
