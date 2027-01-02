//! # Transport::Policy::Wire::Tauri: the Tauri invoke, cancel and field spellings
//!
//! ## Contract
//!
//! - `Command`: the Tauri invoke and channel command spellings.
//! - `Envelope`: the Tauri cancel envelope scalar spellings.
//! - `Field`: the Tauri request and cancel envelope field names.
//!
//! ## Limits
//!
//! - String constants only; adapters own framing and serialization.

/// the Tauri invoke and channel command spellings
#[path = "Tauri/Command.rs"]
pub mod Command;

/// the Tauri cancel envelope scalar spellings
#[path = "Tauri/Envelope.rs"]
pub mod Envelope;

/// the Tauri request and cancel envelope field names
#[path = "Tauri/Field.rs"]
pub mod Field;
