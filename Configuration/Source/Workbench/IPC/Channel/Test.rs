//! # IPC::Channel::Test: channel table, priority lane and TypeScript mirror tests
//!
//! ## Contract
//!
//! - `Contract::RoundTrip`: every wire string parses back to its own variant.
//! - `Contract::PriorityIsTotal`, `Contract::UserActionIsHigh`,
//!   `Contract::BackgroundIsLow`: every variant maps to a priority lane and the
//!   lanes classify direct user actions and background work.
//! - `Contract::RejectsUnknown`, `Contract::UniqueWireStrings`: unknown wires
//!   are refused and no two variants share a wire.
//! - `Mirror::RustAndTypeScriptTablesAgree`, `Mirror::Witness*`,
//!   `Mirror::ScraperIgnoresCommentedOutChannels`: the hand-maintained TS
//!   mirrors are read comment-aware and a swapped, aliased, duplicated or
//!   absent mirror is handled honestly.
//! - `Mirror::EveryMountainDispatchWireIsInTheRegistry`: every wire Mountain's
//!   `DispatchMatch.rs` handles is in the registry.
//! - `Route::RouteMirrorAgrees`: `Route` matches its TS mirror.
//!
//! ## Limits
//!
//! - `Mirror::RustAndTypeScriptTablesAgree`,
//!   `Mirror::EveryMountainDispatchWireIsInTheRegistry` and
//!   `Route::RouteMirrorAgrees` report `NotEvaluated` when a sibling Element is
//!   absent; a standalone Common checkout never claims agreement.

/// Shared test fixtures: the alias table and the declared `(Variant, Wire)`
/// rows.
#[path = "Test/Support.rs"]
mod Support;

/// Channel table and priority lane tests.
#[path = "Test/Contract.rs"]
mod Contract;

/// TypeScript mirror parity tests.
#[path = "Test/Mirror.rs"]
mod Mirror;

/// Route mirror parity tests.
#[path = "Test/Route.rs"]
mod Route;
