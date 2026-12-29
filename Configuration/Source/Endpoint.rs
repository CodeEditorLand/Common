//! # Common::Endpoint: the one authored table of fixed network endpoints
//!
//! ## Contract
//!
//! - `Row::Struct`: `Service`, `DefaultPort`, `Host`, `EnvironmentOverride`,
//!   `Aliases`, `Protocol` and `Owner` — the only declaration of a fixed
//!   loopback port.
//! - `Table::Rows`: the authored rows for Mountain gRPC, Cocoon gRPC, Air gRPC,
//!   Grove gRPC, the Mountain DebugREPL server, its functional-smoke probe
//!   default and the WebView2 debug CDP listener. `Common::Generated::Endpoint`
//!   projects each row to `*_DefaultPort`, `*_DefaultHost`, `*_DefaultAddress`
//!   (`host:port`), `*_LoopbackV6Address` (`[::1]:port`) and
//!   `*_EnvironmentOverride`.
//! - `Validate::Fn(Rows) -> Result<(), Error>`: refuses empty fields, a port
//!   outside `1..=65535`, a duplicate service, a duplicate default port
//!   (duplicate binding) and a duplicate override/alias name.
//! - `Resolve::Fn(Rows, Service, Lookup) -> Result<u16, Error>`: resolves the
//!   environment override (or alias), refuses an unparseable or zero value, and
//!   falls back to the row's default port when no override is set.
//! - `MountaingRPC`, `CocoongRPC`, `AirgRPC`, `GrovegRPC`, `MountainDebugREPL`,
//!   `MountainDebugREPLProbe` and `WebView2CDP` name the fixed services;
//!   dynamic ephemeral listeners (`0` = ephemeral) stay runtime-resolved and
//!   are not constants here.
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
//! - The WebView2 CDP listener (`CdpPort`, 9222) is the single CDP endpoint;
//!   the functional-smoke harness, the scenario runner and packaged launches
//!   all resolve that row and override.
//! - Air's existing full-address override `AIR_GRPC_BIND_ADDRESS` is not a
//!   port-only override; `AIR_GRPC_PORT` names the canonical port override.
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
