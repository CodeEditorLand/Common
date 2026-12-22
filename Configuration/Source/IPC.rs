//! # IPC: the inter-process communication contract
//!
//! ## Contract
//!
//! - Declares `Channel`, `ChannelStub`, `DTO`, `EstablishHostConnection`,
//!   `Notify`, `Provider`, `Proxy`, `Request`, `SkyEvent`, `Wire` and the
//!   test-only `TypeScriptRegistry`.
//! - `ChannelStub::Declared` owns the Rust lookup for the authored stub rows:
//!   listed rows return their declared value verbatim, unlisted channel/method
//!   is refused with `Common::Enum::IPCError` (mechanism:
//!   `ChannelStub::Declared`).
//! - `ChannelStub::Resolve` is the honest dispatch refusal for every authored
//!   stub row: it refuses with `Common::Enum::NotImplemented` naming the
//!   channel, method and the lane-owned Elements that own the behaviour
//!   (mechanism: `ChannelStub::Resolve`).
//! - `MUST NOT` compile `TypeScriptRegistry` into the library (mechanism:
//!   `#[cfg(test)]`).
//!
//! ## Limits
//!
//! - Does not dispatch IPC itself: live unhandled-channel hydration and routing
//!   belong to the lane-owned Wind Element
//!   (`Element/Wind/Source/IPC/ChannelStub.ts`,
//!   `Element/Wind/Source/Service/TauriMainProcessService.ts`) and real
//!   handlers belong to Mountain's IPC router; `ChannelStub::Resolve` refuses
//!   every authored stub row rather than reporting it as executed, and
//!   `ChannelStub::Declared` only exposes the inert authored value.
//!
//! Schema index: `IPC` declares the `IPC` namespace and its children.

/// Enumerated IPC channel identifiers for Wind and Mountain invocations.
pub mod Channel;

/// The authored stub table, its `Declared` lookup and its honest `Resolve`
/// refusal for channels with no Mountain handler.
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

/// Enumerated Mountain to Sky/Wind event identifiers.
pub mod SkyEvent;

/// The shared generator for a variant-to-wire enum (`DefineWireEnum!`).
pub mod Wire;

/// Comment-aware reader for the TypeScript registry mirrors, shared by the
/// `Channel` and `SkyEvent` parity tests. Test-only: never compiled into the
/// library.
#[cfg(test)]
pub(crate) mod TypeScriptRegistry;
