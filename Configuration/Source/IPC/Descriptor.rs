//! # IPC::Descriptor: the canonical IPC/channel/dispatch descriptor owner
//!
//! ## Contract
//!
//! - `Table::Rows()` is the one authored row table, built by
//!   `DefineIpcDescriptors!` from `Row` constructors: 597 Channel identity/
//!   priority rows, 172 SkyEvent rows, 128 Route rows (Alias 8, Predicate 2,
//!   Tier 20, Swallow 41, StockChannel 38, DisabledWire 15, Pinned 4), 20
//!   ChannelEvent Binding rows and 9 Renderer rows (Send 3, Event 2,
//!   Internal 4). `Table::{Channels,Events,Routes,Bindings,Renderers}` and the
//!   by-variant/by-wire lookups expose typed views over that table.
//! - `Row` owns the closed schema enums (`Kind`, `Priority`, `Direction`,
//!   `Dispatch`, `Route`, `Binding`, `Renderer`) and the `CommandSpec`/
//!   `CommandArg` shapes; `Validate::Rows`/`Validate::Fn` check table
//!   invariants (unique identity/wire rows, route/binding/renderer shape and
//!   wire referents).
//! - Re-exported through `Common::Workbench::IPC::Descriptor` and
//!   `Common::IPC::Descriptor`; the legacy `Channel`/`SkyEvent`/`Route`
//!   carriers remain live projections until their cutover.
//!
//! ## Limits
//!
//! - This first slice owns Channel identity/priority, SkyEvent, Route, Binding
//!   and Renderer rows. Channel `Dispatch`/`Target` (handler/prefix/tier/
//!   bridge/discard/disabled/custom/stub) and `CommandSpec` rows, generated
//!   Rust/TS projections, CodegenSync/DeriveHandler readers and consumer
//!   cutover remain for the follow-up slices in task-198/task-247/248/249.
//! - Pure data/validation only; it does not register a gate/validator (task-249
//!   owns the single coverage gate entry) and changes no live carrier or
//!   consumer behavior.

#![allow(dead_code)]

pub mod Macro;

pub mod Row;

pub mod Table;

pub mod Validate;

pub use Row::{Binding, CommandArg, CommandSpec, Direction, Dispatch, Kind, Priority, Renderer, Route};

pub use Table::Rows;
