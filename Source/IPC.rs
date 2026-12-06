//! # IPC Service
//!
//! Channel registry, Sky event table, provider trait, DTOs and effect
//! constructors for inter-process communication.
//!
//! Schema index: `IPC` declares the `IPC` namespace and its children.

/// Enumerated IPC channel identifiers for Wind ↔ Mountain invocations.
pub mod Channel;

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
