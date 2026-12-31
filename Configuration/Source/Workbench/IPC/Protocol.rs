//! # IPC::Protocol: channel and event registries, DTOs and wire helpers
//!
//! Router for the protocol children; each child owns its contract.

/// Enumerated IPC channel identifiers for Wind and Mountain invocations.
#[path = "Channel.rs"]
pub mod Channel;

/// Data Transfer Objects for IPC messages (e.g., the routing target).
#[path = "DTO.rs"]
pub mod DTO;

/// Typed request-origin provenance shared by Wind, Mountain and Sky.
#[path = "Origin.rs"]
pub mod Origin;

/// Enumerated Mountain to Sky/Wind event identifiers.
#[path = "SkyEvent.rs"]
pub mod SkyEvent;

/// The shared generator for a variant-to-wire enum (`DefineWireEnum!`).
#[path = "Wire.rs"]
pub mod Wire;
