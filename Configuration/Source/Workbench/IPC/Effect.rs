//! # IPC::Effect: sidecar effect constructors and the provider contract
//!
//! Router for the effect children; each child owns its contract.

/// Effect constructor that performs the sidecar handshake.
#[path = "EstablishHostConnection.rs"]
pub mod EstablishHostConnection;

/// Effect constructor for sending fire-and-forget notifications to a sidecar.
#[path = "Notify.rs"]
pub mod Notify;

/// Abstract service trait for inter-process communication with sidecars.
#[path = "Provider.rs"]
pub mod Provider;

/// Effect constructor that proxies a generic RPC call to a target sidecar.
#[path = "Proxy.rs"]
pub mod Proxy;

/// Effect constructor for sending request-response RPC calls to a sidecar.
#[path = "Request.rs"]
pub mod Request;
