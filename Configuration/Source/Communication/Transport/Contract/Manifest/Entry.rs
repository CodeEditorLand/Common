//! # Transport::Manifest::Entry: the typed manifest rows
//!
//! ## Contract
//!
//! - `Row::Entry::Struct` is one manifest row: `ID`, `Kind`, `Direction`,
//!   primary `Wire`, `Shape`, optional `Proxy`, required `Handler`, optional
//!   `EffectClaim`, optional `ChannelID`, `Cancellation`, `Priority`, `Owner`
//!   and the `Transports` that can carry it.
//! - `Row::Channel::Struct` is one transport channel row: `ID`, `Wire`,
//!   `NumericID`, `Kind`, `Methods`, `Events`, optional `Proxy`/`Handler`,
//!   `Cancellation`, `Backpressure` and `Reconnect`.
//! - `Vocabulary::Wire::Enum` names the concrete carrier: `gRPCNative`,
//!   `gRPCWeb`, `TauriIPC`, `TauriChannel`, `TauriEvents`, `WebSocket`,
//!   `ElectronIPC` or `None`. `Wire::Type() -> Transport::Type::Enum` maps it
//!   onto the existing transport-family enum (`gRPC`, `IPC`, `WASM`, `Unknown`)
//!   so no second family enum exists.
//! - `Priority` is the existing `IPC::Channel::Priority::Enum`, serialized as
//!   `High`/`Normal`/`Low` by `Priority::Serde`; `Priority::Name::Fn` and
//!   `Priority::FromName::Fn` expose the same spelling.
//! - `Vocabulary::Plane::Enum` names the owning product plane as a typed view
//!   of `Store::Foundation::Vocabulary::Plane`; `Plane::AsStr` and `FromStr`
//!   read the Store vocabulary constants so the spellings cannot drift.
//! - `Vocabulary::ShapeSource::Enum` names where a shape is owned: `Rest`,
//!   `Protocol`, `Common`, `Proto` or `None`; `ShapeRef::None()` builds the
//!   empty shape.
//! - `MUST` round-trip every row through serde with the declared spellings
//!   (mechanism: derives plus `Priority::Serde`).
//! - The flat `Entry::*` names (`Entry`, `Channel`, `Kind`, `Direction`,
//!   `Wire`, `Plane`, `ShapeSource`, `ShapeRef`, `ProxyRef`, `HandlerRef`,
//!   `EffectClaimRef`, `ChannelID`, `Cancellation`, `Backpressure`,
//!   `BackpressureMode`, `Reconnect`, `ChannelKind`, `PriorityName`,
//!   `PriorityFromName`) remain as aliases for direct callers.
//! - `Compact` is the packed static representation of the same rows (parallel
//!   columns over one `Strings` pool, `u16` string indices, Copy enums and flat
//!   index lists); its `Build` maps one packed row at a time into the owned
//!   rows and reuses the existing `None()` policy owners.
//!
//! ## Limits
//!
//! - `Wire::Type()` maps `WebSocket` and `None` to
//!   `Transport::Type::Enum::Unknown`: the existing family enum has no
//!   WebSocket family and this module does not widen it.
//! - The reference structs (`ProxyRef`, `HandlerRef`, `EffectClaimRef`) are
//!   keys into their owning tables, not copies of
//!   `Store::Contract::Proxy::Type`, `HandlerRegistry` rows or
//!   `Rest::Fact::Upstream::EffectClaims::Contract::Row::Struct`.
//! - The row types are plain declarations: `Validate` owns consistency checks
//!   and `Lookup` owns resolution; nothing here dispatches or encodes.

/// The manifest row types: `Entry` and `Channel`.
pub mod Row;

/// The compact borrowed row tables and their owned-row builder.
pub mod Compact;

/// The row vocabulary enums: `Kind`, `Direction`, `Wire`, `Plane`,
/// `ShapeSource`, `BackpressureMode` and `ChannelKind`.
pub mod Vocabulary;

/// Reference structs: `ShapeRef`, `ProxyRef`, `HandlerRef`, `EffectClaimRef`
/// and `ChannelID`.
pub mod Reference;

/// Channel policy structs: `Cancellation`, `Backpressure` and `Reconnect`.
pub mod Policy;

/// Priority lane name helpers and the serde adapter.
pub mod Priority;

pub use Policy::{

	Backpressure::Struct as Backpressure,

	Cancellation::Struct as Cancellation,

	Reconnect::Struct as Reconnect,
};

pub use Priority::{

	FromName::Fn as PriorityFromName,

	Name::Fn as PriorityName,
};

pub use Reference::{

	ChannelID::Struct as ChannelID,

	EffectClaimRef::Struct as EffectClaimRef,

	HandlerRef::Struct as HandlerRef,

	ProxyRef::Struct as ProxyRef,

	ShapeRef::Struct as ShapeRef,
};

pub use Row::{Channel::Struct as Channel, Entry::Struct as Entry};

pub use Vocabulary::{

	BackpressureMode::Enum as BackpressureMode,

	ChannelKind::Enum as ChannelKind,

	Direction::Enum as Direction,

	Kind::Enum as Kind,

	Plane::Enum as Plane,

	ShapeSource::Enum as ShapeSource,

	Wire::Enum as Wire,
};
