//! # IPC::ChannelStub: the authored stub table and its refusal
//!
//! ## Contract
//!
//! - `Table::Const: &[(&str, &str)]` holds `(Channel, Methods JSON)` rows for
//!   channels the workbench calls that have no Mountain handler; it is the
//!   authored source for Wind's generated `ChannelStubMap.ts`.
//! - `Table::Const` is empty after the burn-down: every channel without a
//!   Mountain handler is an ack-only event channel declared in `IPC::Channel`
//!   and hydrated/routed by the lane-owned Wind service, so no authored stub
//!   row remains (mechanism: `Declared::Fn` and `Resolve::Fn` refuse every
//!   lookup).
//! - `MUST` encode `undefined` as `{"__Stub":"Undefined"}` and a settled
//!   Promise as `{"__Stub":"Resolved","Value":...}` (mechanism: documented JSON
//!   sentinel convention).
//! - `MUST` keep every row mirrored in
//!   `Element/Wind/Source/IPC/ChannelStubMap.ts` (mechanism: `StubMirrorAgrees`
//!   test).
//! - `Declared::Fn(Channel, Method) -> Result<Value, Common::Enum>` returns the
//!   declared value for a listed channel/method and refuses an unlisted channel
//!   or method with `Common::Enum::IPCError` naming both (mechanism:
//!   `Table::Const` lookup, `serde_json` parse and the `Declared::Fn*` tests).
//! - `Resolve::Fn(Channel, Method) -> Result<Value, Common::Enum>` is the
//!   honest dispatch refusal: every row in `Table::Const` is an inert workbench
//!   stub, so `Resolve::Fn` refuses it with `Common::Enum::NotImplemented`
//!   naming the channel, method and the lane-owned Elements that own the
//!   behaviour (Wind hydration, Mountain handlers); unlisted channels/methods
//!   are refused with `Common::Enum::IPCError` (mechanism: `Table::Const`
//!   lookup and the `Resolve::Fn*` tests).
//! - `MUST NOT` answer an unlisted channel or method silently, and `MUST NOT`
//!   report a stub row as executed (mechanism: `Resolve::Fn` returns `Err`).
//!
//! ## Limits
//!
//! - Does not execute the live workbench dispatch: hydration of the `__Stub`
//!   sentinels and the routing of unhandled channels live in the lane-owned
//!   Wind Element (`Element/Wind/Source/IPC/ChannelStub.ts` and
//!   `Element/Wind/Source/Service/TauriMainProcessService.ts`); real channel
//!   handlers live in Mountain's IPC router. Common owns the authored table,
//!   the `Declared::Fn` lookup and the honest `Resolve::Fn` refusal only.
//! - Does not hydrate the sentinels: `Declared::Fn` returns the declared JSON
//!   verbatim, including `{"__Stub":...}`; Wind's `HydrateStub` owns that.
//! - Does not validate that `Methods` is a JSON object: the scanner in
//!   `Maintain Codegen Sync` refuses a non-object row. A standalone Common
//!   checkout reports `NotEvaluated` instead of agreement.
//! - Does not declare the ack-only event channels themselves: they live in
//!   `IPC::Channel` (`StorageOnDidChangeItems`, `StorageLogStorage`,
//!   `WorkSpacesOnDidChangeWorkSpaceFolders`,
//!   `WorkSpacesOnDidChangeWorkSpaceName`) and are routed by Wind, not by an
//!   inert Common stub row.

/// `(Channel, Methods JSON)` rows, in declaration order.
#[path = "ChannelStub/Table.rs"]
pub mod Table;

/// Looks up the declared value for one stub method without executing it.
///
/// Returns the declared JSON value verbatim (including `{"__Stub":...}`
/// sentinels) or refuses with `Common::Enum::IPCError` when the channel has no
/// row or the row does not declare `Method`.
#[path = "ChannelStub/Declared.rs"]
pub mod Declared;

/// Refuses to execute a stub method, naming the lane-owned Elements that own
/// the behaviour.
///
/// `Table::Const` rows are inert workbench stubs: Common cannot dispatch them.
/// Hydration belongs to Wind's `IPC/ChannelStub.ts` and real handlers belong
/// to Mountain's IPC router. A listed row returns
/// `Common::Enum::NotImplemented`; an unlisted channel or method returns
/// `Common::Enum::IPCError` from `Declared::Fn`.
#[path = "ChannelStub/Resolve.rs"]
pub mod Resolve;

#[cfg(test)]
#[path = "ChannelStub/tests.rs"]
mod tests;
