//! # Common::Test::TransportManifest: typed transport manifest contract tests
//!
//! ## Contract
//!
//! - `Wire_*`: every `Wire` maps onto the existing `Transport::Type::Enum`
//!   family, round-trips through `AsStr`/`FromStr`, and refuses an unknown or
//!   empty spelling.
//! - `Entry_*`: a valid entry, event and channel-call row validate; serde
//!   round-trips the full row with the `Priority` lane name; empty/whitespace
//!   ids, inconsistent transports, kind/direction mismatches and malformed refs
//!   are refused.
//! - `Channel_*`: valid call/event/duplex rows validate; empty ids,
//!   `Wire::None`, kind/list mismatches, duplicate methods, malformed
//!   backpressure and reconnect policies are refused.
//! - `Validate_*` / `Catalog_*`: collection validation refuses duplicate ids
//!   and duplicate non-zero numeric ids; the manifest check refuses an
//!   unresolved `ChannelId`; `Catalog` lookups find rows by id, numeric id,
//!   kind, owner, priority, wire, channel and method.
//! - `MUST` fail when a row is accepted despite violating the contract or when
//!   a lookup returns a wrong or default row (mechanism:
//!   `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - Pure in-memory tests: no filesystem, no generated table, no transport
//!   dispatch and no process.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Common::{
	IPC::Channel::Priority,
	Transport::{
		Manifest::{
			Entry::{
				Backpressure,
				BackpressureMode,
				Cancellation,
				Channel,
				ChannelId,
				ChannelKind,
				Direction,
				EffectClaimRef,
				Entry,
				HandlerRef,
				Kind,
				Plane,
				PriorityFromName,
				PriorityName,
				ProxyRef,
				Reconnect,
				ShapeRef,
				ShapeSource,
				Wire,
			},
			Lookup::{self, Catalog},
			Validate,
		},
		Type,
	},
};

/// A valid request row used as the mutation base.
fn BaseEntry() -> Entry {
	Entry {
		ID:"ipc:configuration:get".to_string(),

		Kind:Kind::Request,

		Direction:Direction::ClientToHost,

		Wire:Wire::TauriChannel,

		Shape:ShapeRef::New(
			"ConfigurationGet",
			"rest:configuration:get",
			ShapeSource::Rest,
		),

		Proxy:None,

		Handler:HandlerRef::New(
			"configuration:get",
			"Configuration::Get",
			"Fn",
		),

		EffectClaim:Some(EffectClaimRef::New(
			"Configuration",
			"configuration:get",
		)),

		ChannelId:None,

		Cancellation:Cancellation::Operation("$cancel"),

		Priority:Priority::Enum::High,

		Owner:Plane::Tauri,

		Transports:vec![Wire::TauriChannel, Wire::GrpcNative],
	}
}

/// A valid channel-call row bound to the `configuration` channel.
fn ChannelEntry() -> Entry {
	let mut Row = BaseEntry();

	Row.ID = "channel:configuration:get".to_string();

	Row.Kind = Kind::ChannelCall;

	Row.ChannelId = Some(ChannelId::New("configuration"));

	Row.Transports = vec![Wire::TauriChannel];

	Row
}

/// A valid host-to-client event row.
fn EventEntry() -> Entry {
	let mut Row = BaseEntry();

	Row.ID = "sky://configuration/changed".to_string();

	Row.Kind = Kind::Event;

	Row.Direction = Direction::HostToClient;

	Row.Wire = Wire::TauriEvents;

	Row.Shape = ShapeRef::New(
		"ConfigurationChanged",
		"sky://configuration/changed",
		ShapeSource::Common,
	);

	Row.EffectClaim = None;

	Row.Transports = vec![Wire::TauriEvents, Wire::GrpcNative];

	Row.Priority = Priority::Enum::Low;

	Row.Owner = Plane::RendererMain;

	Row
}

/// A valid call-kind channel row.
fn BaseChannel() -> Channel {
	Channel {
		ID:ChannelId::New("configuration"),

		Wire:Wire::TauriChannel,

		NumericId:1001,

		Kind:ChannelKind::Call,

		Methods:vec!["get".to_string(), "update".to_string()],

		Events:Vec::new(),

		Proxy:None,

		Handler:Some(HandlerRef::New(
			"configuration:get",
			"Configuration::Get",
			"Fn",
		)),

		Cancellation:Cancellation::None(),

		Backpressure:Backpressure::None(),

		Reconnect:Reconnect::None(),
	}
}

/// Every wire maps to the existing transport family and round-trips by name.
#[test]
fn Wire_Maps_To_Transport_Type() {
	assert_eq!(Wire::GrpcNative.Type(), Type::Enum::gRPC);

	assert_eq!(Wire::GrpcWeb.Type(), Type::Enum::gRPC);

	assert_eq!(Wire::TauriIPC.Type(), Type::Enum::IPC);

	assert_eq!(Wire::TauriChannel.Type(), Type::Enum::IPC);

	assert_eq!(Wire::TauriEvents.Type(), Type::Enum::IPC);

	assert_eq!(Wire::ElectronIPC.Type(), Type::Enum::IPC);

	assert_eq!(Wire::WebSocket.Type(), Type::Enum::Unknown);

	assert_eq!(Wire::None.Type(), Type::Enum::Unknown);

	assert!(Wire::GrpcNative.IsGrpc());

	assert!(Wire::GrpcWeb.IsGrpc());

	assert!(!Wire::TauriIPC.IsGrpc());

	assert!(Wire::TauriIPC.IsTauri());

	assert!(Wire::TauriChannel.IsTauri());

	assert!(Wire::TauriEvents.IsTauri());

	assert!(!Wire::ElectronIPC.IsTauri());

	assert!(Wire::ElectronIPC.IsConcrete());

	assert!(!Wire::None.IsConcrete());

	for Variant in [
		Wire::GrpcNative,
		Wire::GrpcWeb,
		Wire::TauriIPC,
		Wire::TauriChannel,
		Wire::TauriEvents,
		Wire::WebSocket,
		Wire::ElectronIPC,
		Wire::None,
	] {
		assert_eq!(
			Variant,
			Variant.AsStr().parse::<Wire>().expect("wire round-trip"),
			"{} failed round-trip",
			Variant.AsStr()
		);
	}

	assert!("Tauri".parse::<Wire>().is_err());

	assert!("".parse::<Wire>().is_err());
}

/// Every plane round-trips by name and an unknown plane is refused.
#[test]
fn Plane_Round_Trips() {
	for Variant in [
		Plane::RendererMain,
		Plane::RendererExtHost,
		Plane::ExtHostMain,
		Plane::SharedProcess,
		Plane::SkyBridge,
		Plane::Tauri,
		Plane::Contribution,
		Plane::Service,
		Plane::Host,
		Plane::Artifact,
		Plane::Proxy,
		Plane::Route,
		Plane::Boundary,
	] {
		assert_eq!(
			Variant,
			Variant.AsStr().parse::<Plane>().expect("plane round-trip"),
			"{} failed round-trip",
			Variant.AsStr()
		);
	}

	assert!("Other".parse::<Plane>().is_err());
}

/// The full entry row round-trips through serde with the declared spellings.
#[test]
fn Entry_Serde_Round_Trips() {
	let Original = BaseEntry();

	let Text = serde_json::to_string(&Original).expect("serialize");

	let Parsed:Entry = serde_json::from_str(&Text).expect("deserialize");

	assert_eq!(Original, Parsed);

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("json value");

	assert_eq!(Value["Priority"], "High");

	assert_eq!(Value["Wire"], "TauriChannel");

	assert_eq!(Value["Transports"][0], "TauriChannel");

	assert_eq!(Value["Kind"], "Request");

	assert_eq!(Value["Direction"], "ClientToHost");

	assert_eq!(Value["Owner"], "Tauri");

	assert!(Value.get("Proxy").is_none());

	assert!(Value.get("ChannelId").is_none());
}

/// The priority lane serializes by name and an unknown lane name is refused.
#[test]
fn Priority_Spellings_Round_Trip() {
	for (Name, Lane) in [
		("High", Priority::Enum::High),
		("Normal", Priority::Enum::Normal),
		("Low", Priority::Enum::Low),
	] {
		let mut Row = BaseEntry();

		Row.Priority = Lane;

		let Text = serde_json::to_string(&Row).expect("serialize");

		let Parsed:Entry = serde_json::from_str(&Text).expect("deserialize");

		assert_eq!(Parsed.Priority, Lane);

		assert_eq!(
			serde_json::to_value(&Row).expect("value")["Priority"],
			Name
		);

		assert_eq!(PriorityName(&Lane), Name);

		assert_eq!(PriorityFromName(Name), Some(Lane));
	}

	let mut Value = serde_json::to_value(BaseEntry()).expect("value");

	Value["Priority"] = serde_json::Value::String("Urgent".to_string());

	assert!(serde_json::from_value::<Entry>(Value).is_err());
}

/// A valid request, channel-call and event row all validate.
#[test]
fn Entry_Validate_Accepts_Valid_Rows() {
	assert!(BaseEntry().Validate().is_ok());

	assert!(ChannelEntry().Validate().is_ok());

	assert!(EventEntry().Validate().is_ok());

	let mut Row = BaseEntry();

	Row.Proxy = Some(ProxyRef::New(
		"MainThreadConfiguration",
		"MainThreadConfigurationShape",
	));

	Row.ChannelId = None;

	Row.Shape = ShapeRef::None();

	Row.EffectClaim = None;

	Row.Transports = vec![Wire::TauriChannel];

	assert!(Row.Validate().is_ok());
}

/// Empty, padded or whitespace-bearing ids are refused.
#[test]
fn Entry_Refuses_Bad_Identity() {
	let mut Row = BaseEntry();

	Row.ID = String::new();

	assert!(Row.Validate().is_err());

	Row.ID = " ipc:configuration:get".to_string();

	assert!(Row.Validate().is_err());

	Row.ID = "ipc:configuration:get ".to_string();

	assert!(Row.Validate().is_err());

	Row.ID = "ipc:configuration get".to_string();

	assert!(Row.Validate().is_err());

	Row.ID = "ipc:configuration\tget".to_string();

	assert!(Row.Validate().is_err());
}

/// The primary wire and the transports list must agree.
#[test]
fn Entry_Refuses_Bad_Transports() {
	let mut Row = BaseEntry();

	Row.Transports = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Transports = vec![Wire::TauriIPC, Wire::GrpcNative];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Transports = vec![Wire::TauriChannel, Wire::TauriChannel];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Transports = vec![Wire::TauriChannel, Wire::None];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Wire = Wire::None;

	assert!(Row.Validate().is_err());

	Row.Transports = Vec::new();

	assert!(Row.Validate().is_ok());
}

/// Kind, direction and channel binding must agree.
#[test]
fn Entry_Refuses_Kind_Direction_Mismatch() {
	let mut Row = BaseEntry();

	Row.Direction = Direction::HostToClient;

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Kind = Kind::Notification;

	Row.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_err());

	let mut Row = EventEntry();

	Row.Direction = Direction::ClientToHost;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.ChannelId = None;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.Direction = Direction::HostToClient;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_ok());

	let mut Row = EventEntry();

	Row.Kind = Kind::ChannelEvent;

	assert!(Row.Validate().is_err());

	Row.ChannelId = Some(ChannelId::New("configuration"));

	assert!(Row.Validate().is_ok());

	Row.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_ok());

	Row.Direction = Direction::ClientToHost;

	assert!(Row.Validate().is_err());
}

/// Malformed shape, proxy, handler, effect-claim, channel-id and cancellation
/// values are refused.
#[test]
fn Entry_Refuses_Malformed_Refs() {
	let mut Row = BaseEntry();

	Row.Proxy = Some(ProxyRef::New("", "MainThreadConfigurationShape"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Proxy = Some(ProxyRef::New("MainThreadConfiguration", ""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.EffectClaim = Some(EffectClaimRef::New("", "configuration:get"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.EffectClaim = Some(EffectClaimRef::New("Configuration", ""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Handler = HandlerRef::New("", "Configuration::Get", "Fn");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Handler = HandlerRef::New("configuration:get", "", "Fn");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Handler =
		HandlerRef::New("configuration:get", "Configuration::Get", "");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Shape = ShapeRef::New("ConfigurationGet", "", ShapeSource::None);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Shape = ShapeRef::New("", "", ShapeSource::Rest);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Shape =
		ShapeRef::New("ConfigurationGet", "bad schema id", ShapeSource::Rest);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.ChannelId = Some(ChannelId::New(""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Cancellation = Cancellation { Supported:true, Method:String::new() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Cancellation =
		Cancellation { Supported:false, Method:"$cancel".to_string() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Cancellation = Cancellation::None();

	assert!(Row.Validate().is_ok());
}

/// Valid call, event and duplex channels validate; malformed rows are refused.
#[test]
fn Channel_Validate_Accepts_And_Refuses() {
	assert!(BaseChannel().Validate().is_ok());

	let mut Row = BaseChannel();

	Row.ID = ChannelId::New(String::new());

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.ID = ChannelId::New("configuration channel");

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Wire = Wire::None;

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Methods = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Event;

	Row.Methods = Vec::new();

	Row.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Event;

	Row.Methods = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Duplex;

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Duplex;

	Row.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Methods = vec!["get".to_string(), "get".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Methods = vec![String::new()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Duplex;

	Row.Events = vec!["changed".to_string(), "changed".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Proxy = Some(ProxyRef::New("", "MainThreadConfigurationShape"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Handler = Some(HandlerRef::New("", "Configuration::Get", "Fn"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Cancellation = Cancellation { Supported:true, Method:String::new() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Backpressure = Backpressure { Mode:BackpressureMode::None, Capacity:8 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Backpressure =
		Backpressure { Mode:BackpressureMode::Bounded, Capacity:0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Backpressure =
		Backpressure { Mode:BackpressureMode::Bounded, Capacity:64 };

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Backpressure =
		Backpressure { Mode:BackpressureMode::DropOldest, Capacity:1 };

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Reconnect =
		Reconnect { Enabled:true, MaxAttempts:0, DelayMilliseconds:100 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Reconnect =
		Reconnect { Enabled:true, MaxAttempts:3, DelayMilliseconds:0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Reconnect =
		Reconnect { Enabled:false, MaxAttempts:3, DelayMilliseconds:0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Reconnect =
		Reconnect { Enabled:true, MaxAttempts:3, DelayMilliseconds:100 };

	assert!(Row.Validate().is_ok());
}

/// Collection validation refuses duplicate entry ids, channel ids and non-zero
/// numeric channel ids; zero numeric ids may repeat.
#[test]
fn Validate_Collections_Refuse_Duplicates() {
	assert!(
		Validate::Entries(&[BaseEntry(), EventEntry(), ChannelEntry()]).is_ok()
	);

	assert!(Validate::Entries(&[BaseEntry(), BaseEntry()]).is_err());

	let First = BaseChannel();

	let mut Second = BaseChannel();

	Second.ID = ChannelId::New("configurationTwo");

	Second.NumericId = 1002;

	assert!(Validate::Channels(&[First.clone(), Second.clone()]).is_ok());

	let mut DuplicateID = First.clone();

	DuplicateID.NumericId = 2002;

	assert!(Validate::Channels(&[First.clone(), DuplicateID]).is_err());

	let mut DuplicateNumeric = First.clone();

	DuplicateNumeric.ID = ChannelId::New("configurationTwo");

	assert!(Validate::Channels(&[First.clone(), DuplicateNumeric]).is_err());

	let mut ZeroOne = First.clone();

	ZeroOne.NumericId = 0;

	let mut ZeroTwo = First.clone();

	ZeroTwo.ID = ChannelId::New("configurationTwo");

	ZeroTwo.NumericId = 0;

	assert!(Validate::Channels(&[ZeroOne, ZeroTwo]).is_ok());
}

/// The manifest check resolves every entry `ChannelId` to a channel row.
#[test]
fn Validate_Manifest_Resolves_Channel_Ids() {
	let ChannelRow = BaseChannel();

	assert!(
		Validate::Manifest(
			&[BaseEntry(), ChannelEntry()],
			&[ChannelRow.clone()]
		)
		.is_ok()
	);

	assert!(Validate::Manifest(&[ChannelEntry()], &[]).is_err());

	let mut Unknown = ChannelEntry();

	Unknown.ChannelId = Some(ChannelId::New("missing"));

	assert!(Validate::Manifest(&[Unknown], &[ChannelRow]).is_err());

	assert!(Validate::Manifest(&[BaseEntry(), BaseEntry()], &[]).is_err());
}

/// Catalog lookups resolve rows by id, numeric id, kind, owner, priority,
/// wire, channel and method; absent keys return `None`.
#[test]
fn Catalog_Lookups() {
	let mut Filesystem = BaseChannel();

	Filesystem.ID = ChannelId::New("localFilesystem");

	Filesystem.Wire = Wire::TauriIPC;

	Filesystem.NumericId = 1002;

	Filesystem.Kind = ChannelKind::Duplex;

	Filesystem.Methods = vec!["readFile".to_string()];

	Filesystem.Events = vec!["fileChange".to_string()];

	let Catalog = Catalog::New(
		vec![BaseEntry(), EventEntry(), ChannelEntry()],
		vec![BaseChannel(), Filesystem],
	)
	.expect("valid catalog");

	assert_eq!(
		Catalog.Entry("ipc:configuration:get").map(|Each| Each.ID.as_str()),
		Some("ipc:configuration:get")
	);

	assert!(Catalog.Entry("missing").is_none());

	assert_eq!(
		Catalog.Channel("configuration").map(|Each| Each.NumericId),
		Some(1001)
	);

	assert!(Catalog.Channel("missing").is_none());

	assert_eq!(
		Catalog.ChannelByNumericId(1002).map(|Each| Each.ID.AsStr()),
		Some("localFilesystem")
	);

	assert!(Catalog.ChannelByNumericId(0).is_none());

	assert!(Catalog.ChannelByNumericId(9999).is_none());

	assert_eq!(Catalog.EntriesByKind(Kind::Request).len(), 1);

	assert_eq!(Catalog.EntriesByKind(Kind::Event).len(), 1);

	assert_eq!(Catalog.EntriesByKind(Kind::ChannelCall).len(), 1);

	assert_eq!(Catalog.EntriesByKind(Kind::Notification).len(), 0);

	assert_eq!(Catalog.EntriesByOwner(Plane::Tauri).len(), 2);

	assert_eq!(Catalog.EntriesByOwner(Plane::RendererMain).len(), 1);

	assert_eq!(Catalog.EntriesByOwner(Plane::Contribution).len(), 0);

	assert_eq!(Catalog.EntriesByPriority(Priority::Enum::High).len(), 2);

	assert_eq!(Catalog.EntriesByPriority(Priority::Enum::Low).len(), 1);

	assert_eq!(Catalog.EntriesByPriority(Priority::Enum::Normal).len(), 0);

	assert_eq!(Catalog.EntriesByWire(Wire::TauriChannel).len(), 2);

	assert_eq!(Catalog.EntriesByWire(Wire::TauriEvents).len(), 1);

	assert_eq!(Catalog.EntriesByWire(Wire::GrpcNative).len(), 0);

	assert_eq!(Catalog.EntriesForChannel("configuration").len(), 1);

	assert!(Catalog.EntriesForChannel("missing").is_empty());

	assert_eq!(Catalog.ChannelsByWire(Wire::TauriChannel).len(), 1);

	assert_eq!(Catalog.ChannelsByWire(Wire::TauriIPC).len(), 1);

	assert_eq!(
		Catalog.ChannelForMethod("readFile").map(|Each| Each.ID.AsStr()),
		Some("localFilesystem")
	);

	assert!(Catalog.ChannelForMethod("missing").is_none());

	assert!(
		Lookup::FindEntry(&Catalog.Entries, "sky://configuration/changed")
			.is_some()
	);

	assert!(Lookup::FindEntry(&Catalog.Entries, "missing").is_none());

	assert!(Lookup::FindChannel(&Catalog.Channels, "configuration").is_some());

	assert!(Lookup::FindChannel(&Catalog.Channels, "missing").is_none());
}

/// `Catalog::New` refuses a manifest that fails validation.
#[test]
fn Catalog_Refuses_Invalid_Manifests() {
	assert!(
		Catalog::New(vec![BaseEntry(), BaseEntry()], vec![BaseChannel()])
			.is_err()
	);

	assert!(Catalog::New(vec![ChannelEntry()], Vec::new()).is_err());

	let mut Bad = BaseEntry();

	Bad.Wire = Wire::None;

	assert!(Catalog::New(vec![Bad], vec![BaseChannel()]).is_err());

	assert!(Catalog::New(vec![BaseEntry()], vec![BaseChannel()]).is_ok());
}

/// `ShapeRef::None` is the default shape and validates; a source-less shape
/// with a name is refused.
#[test]
fn Shape_None_Is_Default() {
	assert_eq!(ShapeRef::default(), ShapeRef::None());

	assert!(ShapeRef::None().Validate().is_ok());

	assert!(
		ShapeRef::New("ConfigurationGet", "", ShapeSource::Water)
			.Validate()
			.is_ok()
	);

	assert!(ShapeRef::New("", "", ShapeSource::None).Validate().is_ok());
}
