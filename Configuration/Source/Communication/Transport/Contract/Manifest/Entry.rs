//! # Transport::Manifest::Entry: the typed manifest rows
//!
//! ## Contract
//!
//! - `EntryRow = Container<EntryKind>` is one canonical manifest Container row:
//!   `NoticeID` (same value as the Body `ID`) plus typed `EntryBody`
//!   (`Row::Entry::Struct`: `ID`, `Kind`, `Direction`, primary `Wire`, `Shape`,
//!   optional `Proxy`, required `Handler`, optional `EffectClaim`, optional
//!   `ChannelID`, `Cancellation`, `Priority`, `Owner` and the `Transports` that
//!   can carry it.
//! - `ChannelRow = Container<ChannelRowKind>` is one canonical transport
//!   channel Container row: `NoticeID` (same value as the Body `ID`) plus typed
//!   `ChannelBody` (`Row::Channel::Struct`: `ID`, `Wire`, `NumericID`, `Kind`,
//!   `Methods`, `Events`, optional `Proxy`/`Handler`, `Cancellation`,
//!   `Backpressure` and `Reconnect`.
//! - `Vocabulary::Wire::VocabularyWire` names the concrete carrier:
//!   `gRPCNative`, `gRPCWeb`, `TauriIPC`, `TauriChannel`, `TauriEvents`,
//!   `WebSocket`, `ElectronIPC` or `None`. `Wire::Type() ->
//!   Transport::Type::Enum` maps it onto the existing transport-family enum
//!   (`gRPC`, `IPC`, `WASM`, `Unknown`) so no second family enum exists.
//! - `Priority` is the existing `IPC::Channel::Priority::ChannelPriorityEnum`,
//!   serialized as `High`/`Normal`/`Low` by `Priority::Serde`;
//!   `Priority::Name::Fn` and `Priority::FromName::Fn` expose the same
//!   spelling.
//! - `Vocabulary::Plane::VocabularyPlane` names the owning product plane as a
//!   typed view of `Store::Foundation::Contracts::Vocabulary::Plane`; `Plane::AsStr` and
//!   `FromStr` read the Store vocabulary constants so the spellings cannot
//!   drift.
//! - `Vocabulary::ShapeSource::VocabularyShapeSource` names where a shape is
//!   owned: `Rest`, `Protocol`, `Common`, `Proto` or `None`; `ShapeRef::None()`
//!   builds the empty shape.
//! - `MUST` round-trip every row through serde with the declared spellings
//!   (mechanism: derives plus `Priority::Serde`).
//! - `Entry`/`Channel` alias `EntryRow`/`ChannelRow`; `EntryBody`/`ChannelBody`
//!   alias `Row::Entry::Struct`/`Row::Channel::Struct`. `Kind`, `Direction`,
//!   `Wire`, `Plane`, `ShapeSource`, `ShapeRef`, `ProxyRef`, `HandlerRef`,
//!   `EffectClaimRef`, `ChannelID`, `Cancellation`, `Backpressure`,
//!   `BackpressureMode`, `Reconnect`, `ChannelKind`, `PriorityName` and
//!   `PriorityFromName` remain aliases for direct callers.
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
//!   `Store::Contract::Surface::Proxy::Type`, `HandlerRegistry` rows or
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

/// Validates one transport manifest entry Body through its Kind hook.
pub fn Validate_Entry_Body(Body: &EntryBody) -> Result<(), String> {
	Body.Validate()
}

/// Validates one transport channel Body through its Kind hook.
pub fn Validate_Channel_Body(Body: &ChannelBody) -> Result<(), String> {
	Body.Validate()
}

crate::Define_Notice_Kind!(
	EntryKind,
	"TransportManifestEntry",
	EntryBody,
	Validate_Entry_Body
);

crate::Define_Notice_Kind!(
	ChannelRowKind,
	"TransportManifestChannel",
	ChannelBody,
	Validate_Channel_Body
);

/// Canonical Container row carrying one transport manifest entry Body.
pub type EntryRow = crate::Notice::Container<EntryKind>;

/// Existing row alias: `Entry = EntryRow`.
pub type Entry = EntryRow;

/// Canonical Item-role alias for one manifest entry Container row.
pub type EntryNotice = crate::Notice::Notice<EntryKind>;

/// Canonical Container row carrying one transport channel Body.
pub type ChannelRow = crate::Notice::Container<ChannelRowKind>;

/// Existing row alias: `Channel = ChannelRow`.
pub type Channel = ChannelRow;

/// Canonical Item-role alias for one manifest channel Container row.
pub type ChannelNotice = crate::Notice::Notice<ChannelRowKind>;

/// Builds the canonical `Common::Notice::Channel` slot for one manifest channel
/// Body.
pub fn Channel_For(ID: &str, Body: &ChannelBody) -> crate::Notice::Channel {
	crate::Notice::Channel {
		ChannelKind: match Body.Kind {
			ChannelKind::Call => {
				crate::Notice::ChannelKind::Enum::RequestResponse
			},

			ChannelKind::Event => crate::Notice::ChannelKind::Enum::Event,

			ChannelKind::Duplex => crate::Notice::ChannelKind::Enum::Stream,
		},

		ChannelID: ID.to_string(),

		Route: Body.Wire.AsStr().to_string(),

		Table: String::from("TransportManifest"),

		Dispatch: String::from("TransportManifest"),

		Policy: String::from("TransportManifest"),

		Filter: String::new(),

		Subscriber: String::new(),

		Direction: match Body.Kind {
			ChannelKind::Call => String::from("ClientToHost"),

			ChannelKind::Event => String::from("HostToClient"),

			ChannelKind::Duplex => String::from("Bidirectional"),
		},

		Scope: String::from("Transport"),

		Correlation: String::new(),

		Sequence: u64::from(Body.NumericID),

		Retention: String::new(),

		Backpressure: String::from("TransportManifest"),

		Ack: String::new(),

		Reply: String::new(),

		Wire: Body.Wire.AsStr().to_string(),

		Codec: String::from("TransportManifest"),

		Event: Body.Events.join(","),

		Message: Body.Methods.join(","),

		Priority: String::new(),

		Ordering: String::new(),

		Compression: String::new(),

		Transport_Hint: String::new(),
	}
}

/// Builds the canonical `Common::Notice::Channel` slot for one manifest entry
/// Body.
pub fn Entry_Channel_For(ID: &str, Body: &EntryBody) -> crate::Notice::Channel {
	crate::Notice::Channel {
		ChannelKind: match Body.Kind {
			Kind::Request | Kind::ChannelCall => {
				crate::Notice::ChannelKind::Enum::RequestResponse
			},

			Kind::Notification => {
				crate::Notice::ChannelKind::Enum::Notification
			},

			Kind::Event | Kind::ChannelEvent => {
				crate::Notice::ChannelKind::Enum::Event
			},
		},

		ChannelID: Body
			.ChannelID
			.as_ref()
			.map(|Channel_ID| Channel_ID.AsStr().to_string())
			.unwrap_or_else(|| ID.to_string()),

		Route: Body.Wire.AsStr().to_string(),

		Table: String::from("TransportManifest"),

		Dispatch: String::from("TransportManifest"),

		Policy: String::from("TransportManifest"),

		Filter: String::new(),

		Subscriber: String::new(),

		Direction: match Body.Direction {
			Direction::ClientToHost => String::from("ClientToHost"),

			Direction::HostToClient => String::from("HostToClient"),

			Direction::Bidirectional => String::from("Bidirectional"),
		},

		Scope: String::from("Transport"),

		Correlation: String::new(),

		Sequence: 0,

		Retention: String::new(),

		Backpressure: String::from("TransportManifest"),

		Ack: String::new(),

		Reply: String::new(),

		Wire: Body.Wire.AsStr().to_string(),

		Codec: String::from("JSON"),

		Event: match Body.Kind {
			Kind::Event | Kind::ChannelEvent => Body.Handler.Wire.clone(),

			_ => String::new(),
		},

		Message: Body.Handler.Wire.clone(),

		Priority: format!("{:?}", Body.Priority),

		Ordering: String::new(),

		Compression: String::new(),

		Transport_Hint: String::from("TransportManifest"),
	}
}

/// Builds one manifest entry Container row with its canonical Channel slot
/// populated.
pub fn Build_Entry_Row(ID: String, Body: EntryBody) -> EntryRow {
	let Channel = Entry_Channel_For(&ID, &Body);

	EntryRow::From_Parts(
		ID,
		Body,
		Default::default(),
		String::new(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Channel,
		Default::default(),
	)
}

/// Builds one manifest channel Container row with its canonical Channel slot
/// populated.
pub fn Build_Channel_Row(ID: String, Body: ChannelBody) -> ChannelRow {
	let Channel = Channel_For(&ID, &Body);

	ChannelRow::From_Parts(
		ID,
		Body,
		Default::default(),
		String::new(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Channel,
		Default::default(),
	)
}

/// Projects the canonical route row of one manifest channel Container row.
pub fn Route_Of(Row: &ChannelRow) -> crate::Notice::NoticeChannelRoute {
	Row.Channel.Route_Of()
}

/// Projects the canonical delivery row of one manifest channel Container row.
pub fn Delivery_Of(Row: &ChannelRow) -> crate::Notice::NoticeChannelDelivery {
	Row.Channel.Delivery_Of()
}

pub use Policy::{
	Backpressure::PolicyBackpressureRow as Backpressure,
	Cancellation::PolicyCancellationRow as Cancellation,
	Reconnect::PolicyReconnect as Reconnect,
};
pub use Priority::{
	FromName::Fn as PriorityFromName,
	Name::Fn as PriorityName,
};
pub use Reference::{
	ChannelID::ReferenceChannelID as ChannelID,
	EffectClaimRef::ReferenceEffectClaimRef as EffectClaimRef,
	HandlerRef::ReferenceHandlerRef as HandlerRef,
	ProxyRef::ReferenceProxyRef as ProxyRef,
	ShapeRef::ReferenceShapeRef as ShapeRef,
};
pub use Row::{
	Channel::RowChannelRow as ChannelBody,
	Entry::RowEntryRow as EntryBody,
};
pub use Vocabulary::{
	BackpressureMode::VocabularyBackpressureMode as BackpressureMode,
	ChannelKind::VocabularyChannelKindEnum as ChannelKind,
	Direction::VocabularyDirectionEnum as Direction,
	Kind::VocabularyKindEnum as Kind,
	Plane::VocabularyPlane as Plane,
	ShapeSource::VocabularyShapeSource as ShapeSource,
	Wire::VocabularyWire as Wire,
};
