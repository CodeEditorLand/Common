//! # Transport::Policy: the one authored transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy
//!
//! ## Contract
//!
//! - `Vocabulary::TransportCarrier::Enum`: the closed transport set `gRPC`,
//!   `WebSocket`, `MessagePort`, `TauriIPC`, `Stdio` and `IPC`.
//! - `Row::TransportCarrierPolicy::Struct`: one row per carrier naming its
//!   framing, envelope kind, correlation strategy, cancellation strategy, error
//!   shape, backpressure mode and capacity, and coalescing mode; its `Table`
//!   leaf holds every row in `Vocabulary::TransportCarrier::Enum::All` order.
//! - `Row::EnvelopeField::Struct`: one row per
//!   `(Vocabulary::TransportCarrier::Enum, Vocabulary::FieldRole::Enum)` naming
//!   the wire field and its type; `MessagePort` and `Stdio` carry upstream
//!   opaque bytes and declare no Land envelope fields; its `Table` leaf holds
//!   every row in carrier then role order.
//! - `Row::CoalescingPolicy::Struct`: one row per coalescable renderer channel
//!   naming the bounded merge window, capacity and flush ceilings; its `Table`
//!   leaf holds every row.
//! - `Limit`: the one authored set of frame, queue, budget, timeout and Mist
//!   reconnect schedule numbers consumed by the carrier adapters; `Wire`: the
//!   authored Tauri invoke and cancel spellings and Tauri/WebSocket field names.
//! - `CHANNEL_POLICIES` rows are projected from the Common IPC channel registry
//!   by Common's build script; this module owns the carrier, envelope and
//!   coalescing tables and the pure renderers for both projections.
//! - `Validate::Table::Fn` refuses a missing/duplicate carrier or role, an
//!   inconsistent capacity, an empty field or channel, and a non-positive
//!   limit; `Validate::Wire::Fn` refuses an empty or repeated projected channel
//!   wire.
//! - `Render::Rust::Fn`, `Render::TypeScriptPolicy::Fn`,
//!   `Render::TypeScript::Fn` and `Render::TypeScriptConstants::Fn`: pure
//!   functions of this table plus the channel wires; Common's build script
//!   writes the checked-in projections and reruns when the `Policy` barrel, its
//!   leaves or the channel registry changes. The TypeScript projection is split
//!   into a compact carrier/envelope-field/coalescing
//!   `TransportPolicy/Policy.ts` module, the main `TransportPolicy.ts` channel
//!   projection that re-exports it, and the compact scalar-constant
//!   `TransportPolicy/Constants.ts` module re-exported by the main projection.
//!   The Rust projection packs `CHANNEL_POLICIES` through a shared channel-wire
//!   array, one const `Build_Channels` builder and a sorted `u16` index for
//!   `ResolveChannel`; the TypeScript projection emits the same wire array and
//!   sorted index and maps the policy rows from it. The Rust carrier,
//!   envelope-field and coalescing tables use packed `u16`/`u32` columns, one
//!   shared `STRINGS` pool over the envelope field/type and coalescing channel
//!   names, `Text` and const `Build_TransportCarriers` /
//!   `Build_Envelope_Fields` / `Build_Coalescing` builders; the TypeScript
//!   carrier, envelope-field and coalescing tables emit positional column
//!   tuples and map them to the exported row arrays; `ResolveField` and
//!   `ResolveCoalescing` binary-search their sorted index arrays.
//!
//! ## Limits
//!
//! - Pure rendering only: no I/O, no clock, no serialization crate; string
//!   literals escape through `Hosted::Escape::Rust::Fn`, and the build script
//!   owns reading the channel registry and writing the projections.
//! - A policy row declares the contract; carrier adapters still own the I/O
//!   loop, and `MessagePort`/`Stdio` framing remains upstream VS Code's opaque
//!   byte protocol.
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.
//!
//! Schema index: declares the category modules `Identity`, `Vocabulary`, `Row`,
//! `Limit`, `Wire`, `Validate` and `Render`, plus the private `Identifier`
//! spelling helpers.
//!
//! Because: framing constants, correlation field names, queue capacities,
//! coalescing ceilings, cancellation field names and Mist reconnect backoff
//! schedules were repeated in Wind, Mountain, Grove, Vine and Cocoon; one
//! authored table plus one generated projection keeps every carrier on the same
//! policy.

/// the policy schema, version and owner identifiers
#[path = "Policy/Identity.rs"]
pub mod Identity;

/// the closed transport carrier and envelope vocabularies
#[path = "Policy/Vocabulary.rs"]
pub mod Vocabulary;

/// the carrier, envelope-field and coalescing rows and their tables
#[path = "Policy/Row.rs"]
pub mod Row;

/// the authored frame, capacity, budget and timeout numbers
#[path = "Policy/Limit.rs"]
pub mod Limit;

/// the authored Tauri and WebSocket command and field spellings
#[path = "Policy/Wire.rs"]
pub mod Wire;

/// validate the authored policy tables and projected channel wires
#[path = "Policy/Validate.rs"]
pub mod Validate;

/// the pure renderers for the generated Rust and TypeScript projections
#[path = "Policy/Render.rs"]
pub mod Render;

/// the private identifier spelling helpers for the closed vocabularies
#[path = "Policy/Identifier.rs"]
mod Identifier;
