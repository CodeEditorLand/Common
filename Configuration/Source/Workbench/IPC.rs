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
//! ## Categories
//!
//! - `Protocol` groups `Channel`, `ChannelStub`, `DTO`, `SkyEvent`, `Wire`
//!   and the test-only `TypeScriptRegistry`.
//! - `Effect` groups `EstablishHostConnection`, `Notify`, `Provider`, `Proxy`
//!   and `Request`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`IPC::<Child>`) remains valid; `TypeScriptRegistry` keeps its
//! `pub(crate)` visibility.
//!
//! Schema index: `IPC` declares the `IPC` namespace and its category routers.

pub mod Protocol;

pub mod Effect;

pub use Protocol::*;

pub use Effect::*;

#[cfg(test)]
pub(crate) use Protocol::TypeScriptRegistry;
