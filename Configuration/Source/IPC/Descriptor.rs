//! # IPC::Descriptor: the canonical IPC/channel/dispatch descriptor owner
//!
//! ## Contract
//!
//! - `Table::Rows()` is the one authored row table, built by
//!   `DefineIpcDescriptors!` from `Row` constructors: 597 Channel identity/
//!   priority rows, 172 SkyEvent rows, 128 Route rows (Alias 8, Predicate 2,
//!   Tier 20, Swallow 41, StockChannel 38, DisabledWire 15, Pinned 4), 20
//!   ChannelEvent Binding rows and 9 Renderer rows (Send 3, Event 2,
//!   Internal 4), plus full Channel Dispatch/Target/HighFrequency metadata
//!   (187 MountainHandler including the 16 previously missing WIRE_OWNERS
//!   handlers, 366 MountainPrefixArm, 3 NodeTier, 5 CocoonBridge, 21 DiscardAck,
//!   15 Disabled; 19 high-frequency channels) and 170 CommandSpec payloads attached to their
//!   Channel rows (12 File + 158 Domain). `Table::{Channels,Events,Routes, Bindings,Renderers,Commands}` and the by-variant/by-wire/Command lookups
//!   expose typed views over that table.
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
//! - This owner now holds the complete Phase B row data (Channel identity/
//!   priority/dispatch/target/high-frequency, SkyEvent, Route, Binding, Renderer
//!   and CommandSpec). Generated Rust/TS projections, CodegenSync/DeriveHandler
//!   readers, consumer cutover, Notification wrapper fold and validator/gate
//!   folding remain for the following Phase B work/tasks 247-249.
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
