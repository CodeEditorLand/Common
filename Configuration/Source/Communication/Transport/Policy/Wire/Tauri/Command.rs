//! # Transport::Policy::Wire::Tauri::Command: the Tauri invoke and channel command spellings
//!
//! ## Contract
//!
//! - One leaf per authored Tauri command spelled by the Tauri carrier adapters.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// Tauri invoke command carrying one request
#[path = "Command/RequestCommand.rs"]
pub mod RequestCommand;

/// Tauri invoke command carrying one received message or cancel envelope
#[path = "Command/ReceiveCommand.rs"]
pub mod ReceiveCommand;

/// Tauri command and event carrying one framed channel message
#[path = "Command/ChannelFrameCommand.rs"]
pub mod ChannelFrameCommand;
