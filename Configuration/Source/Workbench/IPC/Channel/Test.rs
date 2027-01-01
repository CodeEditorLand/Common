//! # IPC::Channel::Test: channel wire table and priority lane contracts
//!
//! ## Contract
//!
//! - `Contract::RoundTrip`: every wire string parses back to its own variant.
//! - `Contract::PriorityIsTotal`, `Contract::UserActionIsHigh`,
//!   `Contract::BackgroundIsLow`: every variant maps to a priority lane and the
//!   lanes classify direct user actions and background work.
//! - `Contract::RejectsUnknown`, `Contract::UniqueWireStrings`: unknown wires
//!   are refused and no two variants share a wire.
//!
//! ## Limits
//!
//! - The TypeScript mirror (`Channel.ts`, `Channel.Constants.ts`,
//!   `Channel.Table.ts`) is generated from this Rust table by Maintain Codegen
//!   Sync and freshness-checked by the build; no source-text mirror test lives
//!   here.

/// Channel table and priority lane tests.
#[path = "Test/Contract.rs"]
mod Contract;

/// Container/Carrier projection behavior tests (Rows/Graph/Route
/// Links/Facets/TypeRegistry).
#[path = "Test/Projection.rs"]
mod Projection;
