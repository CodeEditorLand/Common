//! # IPC::Descriptor: the canonical IPC/channel/dispatch descriptor owner
//!
//! ## Contract
//!
//! - `Table::Rows()` is the one authored row table, built by
//!   `DefineIpcDescriptors!` from `Row` constructors: 597 Channel identity/
//!   priority rows, 172 SkyEvent rows, 128 Route rows (Alias 8, Predicate 2,
//!   Tier 20, Swallow 41, StockChannel 38, DisabledWire 15, Pinned 4), 20
//!   ChannelEvent Binding rows, 9 Renderer rows (Send 3, Event 2, Internal 4)
//!   and the metadata rows (1 `AliasSpelling`, 11 `DispatchGate`,
//!   10 `HighFrequencyWire`, 24 `CustomTarget` with derived Context/Arguments
//!   shapes and 187 `HandlerSignature` rows for every MountainHandler wire).
//!   Channel rows carry full
//!   Dispatch/Target/HighFrequency metadata: 187 MountainHandler rows (170
//!   helper-registry export paths resolved from `HandlerRegistry` plus 17
//!   explicit targets), 366 MountainPrefixArm, 3 NodeTier, 5 CocoonBridge,
//!   21 DiscardAck and 15 Disabled; 48 Channel rows are high-frequency and
//!   10 runtime-only wires are `HighFrequencyWire` metadata rows
//!   (`storage:compareAndSwap` plus the 9 literal `sky:*` wires). 170
//!   CommandSpec payloads attach to their Channel rows (12 File + 158 Domain).
//!   The `DispatchGate` rows are the `FamilyRoutesToNode` prefix gates,
//!   mapped to capabilities through the `Route::Tier` rows by
//!   `Table::Gated_Capabilities()`; `CustomTarget` rows type the custom
//!   dispatch bodies that have no handler export row.
//!   `Table::{Channels,Events,Routes,Bindings,Renderers,Commands}` and the
//!   by-variant/by-wire/Command lookups expose typed views over that table.
//!   `DomMirrorChannels::Selector` owns the 8 `DOMMirrorChannels` mirror wires
//!   in order and `DomMirrorChannels::Rows()` selects the typed
//!   `(Variant, Wire, DomEvent)` view from `Table::Events()` for
//!   StateAuthority and the generated Wind `SkyEvent.ts` projection.
//! - `Row` owns the closed schema enums (`Kind`, `Priority`, `Direction`,
//!   `Dispatch`, `Route`, `Binding`, `Renderer`) and the `CommandSpec`/
//!   `CommandArg` shapes; `Validate::Rows`/`Validate::Fn` check table
//!   invariants (unique identity/wire rows, route/binding/renderer/metadata
//!   shape, DispatchGate prefix referents and wire referents).
//! - Re-exported through `Common::Workbench::IPC::Descriptor` and
//!   `Common::IPC::Descriptor`; the legacy `Channel`/`SkyEvent`/`Route`
//!   carriers remain live projections until their cutover.
//!
//! ## Limits
//!
//! - This owner holds the complete row data (Channel identity/priority/
//!   dispatch/target/high-frequency, SkyEvent, Route, Binding, Renderer,
//!   CommandSpec and the dispatch-gate/high-frequency/custom-target metadata).
//!   Generated Rust/TS projections, CodegenSync/DeriveHandler readers,
//!   consumer cutover, Notification wrapper fold and validator/gate folding
//!   remain for the following Phases/tasks 247-249/347/353.
//! - Pure data/validation only; it does not register a gate/validator (task-249
//!   owns the single coverage gate entry) and changes no live carrier or
//!   consumer behavior.

#![allow(dead_code)]

#[path = "Descriptor/DomMirrorChannels.rs"]
pub mod DomMirrorChannels;

#[path = "Descriptor/Macro.rs"]
pub mod Macro;

#[path = "Descriptor/Row.rs"]
pub mod Row;

#[path = "Descriptor/Table.rs"]
pub mod Table;

#[path = "Descriptor/Validate.rs"]
pub mod Validate;

pub use Row::{Binding, CommandArg, CommandSpec, Direction, Dispatch, Kind, Priority, Renderer, Route};

pub use Table::Rows;
