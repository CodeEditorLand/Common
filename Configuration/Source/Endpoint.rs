//! # Common::Endpoint: the one authored table of fixed network endpoints
//!
//! ## Contract
//!
//! - `Row::Struct`: `Service`, `DefaultPort`, `EnvironmentOverride`, `Aliases`,
//!   `Protocol` and `Owner` — the only declaration of a fixed loopback port.
//! - `Table::Rows`: the authored rows for Mountain gRPC, Cocoon gRPC, the
//!   Mountain DebugREPL server, its functional-smoke probe default and the Node
//!   inspector/CDP harness default.
//! - `Validate::Fn(Rows) -> Result<(), Error>`: refuses empty fields, a port
//!   outside `1..=65535`, a duplicate service, a duplicate default port
//!   (duplicate binding) and a duplicate override/alias name.
//! - `Resolve::Fn(Rows, Service, Lookup) -> Result<u16, Error>`: resolves the
//!   environment override (or alias), refuses an unparseable or zero value, and
//!   falls back to the row's default port when no override is set.
//! - `MountainGRPC`, `CocoonGRPC`, `MountainDebugREPL`,
//!   `MountainDebugREPLProbe` and `NodeInspectorCDP` name the fixed services;
//!   dynamic CDP/HTTP listeners (`0` = ephemeral) stay runtime-resolved and are
//!   not constants here.
//!
//! ## Limits
//!
//! - Does not bind, dial or read the process environment itself; callers pass a
//!   lookup so tests stay deterministic.
//! - Aliases cover compile-time and runtime spellings of the same override;
//!   `NetworkMountainPort` and `NetworkCocoonPort` are Mountain compile-time
//!   spellings, `MOUNTAIN_GRPC_PORT` and `COCOON_GRPC_PORT` the runtime ones.
//! - The DebugREPL server (`DebugREPLPort`, 5051) and the functional-smoke
//!   probe (`LAND_REPL_PORT`, 5052) are separate rows because their defaults
//!   currently differ; the table makes that drift explicit and validated.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

#[path = "Endpoint/Error.rs"]
pub mod Error;

#[path = "Endpoint/Resolve.rs"]
pub mod Resolve;

#[path = "Endpoint/Row.rs"]
pub mod Row;

#[path = "Endpoint/Table.rs"]
pub mod Table;

#[path = "Endpoint/Validate.rs"]
pub mod Validate;
