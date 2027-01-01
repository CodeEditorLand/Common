//! # Transport::Manifest: the typed transport manifest contract
//!
//! ## Contract
//!
//! - Declares the manifest children: `Entry` (row types), `Validate` (row and
//!   cross-row validation) and `Lookup` (slice lookups and the validated
//!   `Catalog`).
//! - `Entry::Entry` names one callable, notifiable, emittable or channel row;
//!   `Entry::Channel` names one transport channel and its methods, events,
//!   cancellation, backpressure and reconnect policy.
//! - `Entry::Wire` names the concrete carrier (`gRPCNative`, `gRPCWeb`,
//!   `TauriIPC`, `TauriChannel`, `TauriEvents`, `WebSocket`, `ElectronIPC`,
//!   `None`) and maps onto the existing `Transport::Type::Enum` through
//!   `Wire::Type()`; no parallel transport-family enum is declared here.
//! - The `Entry::Entry` row's `Priority` is the existing
//!   `IPC::Channel::Priority::ChannelPriorityEnum`, not a second lane enum.
//! - `Entry::Compact` is the packed static row representation used by the
//!   generated tables (parallel columns over one `Strings` pool, `u16` string
//!   indices, Copy enums and flat index lists); its `Build` maps one packed row
//!   at a time into the owned rows.
//! - `MUST` validate every row before lookup: `Lookup::Catalog::New` calls
//!   `Validate::Manifest` and refuses duplicate ids, unresolved channel ids and
//!   malformed rows (mechanism: `Result`).
//!
//! ## Limits
//!
//! - No generator or Codegen lives here: Maintain derives manifest rows from
//!   Rest and Common facts and emits the tables; this module owns the schema
//!   and its static checks only.
//! - A manifest row is a declaration; nothing here dispatches, emits, encodes
//!   or selects a transport at run time.
//!
//! Schema index: `Transport::Manifest` declares the `Entry`, `Validate` and
//! `Lookup` children.

/// The manifest row types: `Entry`, `Channel`, `Wire`, `Kind`, `Direction`,
/// `Plane`, the reference structs and the cancellation/backpressure/reconnect
/// policies.
pub mod Entry;

/// Row, collection and cross-row manifest validation.
pub mod Validate;

/// Manifest lookups and the validated `Catalog`.
pub mod Lookup;
