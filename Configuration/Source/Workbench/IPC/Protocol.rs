//! # IPC::Protocol: channel and event registries, DTOs and wire helpers
//!
//! Router for the protocol children; each child owns its contract.

/// Enumerated IPC channel identifiers for Wind and Mountain invocations.
#[path = "Channel.rs"]
pub mod Channel;

/// The authored stub table, its `Declared` lookup and its honest `Resolve`
/// refusal for channels with no Mountain handler.
#[path = "ChannelStub.rs"]
pub mod ChannelStub;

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

/// Comment-aware reader for the TypeScript registry mirrors, shared by the
/// `Channel` and `SkyEvent` parity tests. Test-only: never compiled into the
/// library.
#[cfg(test)]
#[path = "TypeScriptRegistry.rs"]
pub(crate) mod TypeScriptRegistry;
