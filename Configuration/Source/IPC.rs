//! # IPC Service
//!
//! ## What this is
//!
//! The module interface for inter-process communication: channel registry,
//! Sky event table, provider trait, DTOs and effect constructors, plus the
//! test-only `TypeScriptRegistry` parity reader.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `IPC::Provider` owns the
//!   IPC contract and its refusals.
//! Schema index: `IPC` declares the `IPC` namespace and its children.

/// Enumerated IPC channel identifiers for Wind ↔ Mountain invocations.
pub mod Channel;

/// The static stub table for channels with no Mountain handler.
pub mod ChannelStub;

/// Data Transfer Objects for IPC messages (e.g., the routing target).
pub mod DTO;

/// Effect constructor that performs the sidecar handshake.
pub mod EstablishHostConnection;

/// Effect constructor for sending fire-and-forget notifications to a sidecar.
pub mod Notify;

/// Abstract service trait for inter-process communication with sidecars.
pub mod Provider;

/// Effect constructor that proxies a generic RPC call to a target sidecar.
pub mod Proxy;

/// Effect constructor for sending request-response RPC calls to a sidecar.
pub mod Request;

/// Enumerated Mountain → Sky/Wind event identifiers.
pub mod SkyEvent;

/// Comment-aware reader for the TypeScript registry mirrors, shared by the
/// `Channel` and `SkyEvent` parity tests. Test-only: never compiled into the
/// library.
#[cfg(test)]
pub(crate) mod TypeScriptRegistry;
