//! # Common::Test::TransportManifest::Catalog::Catalog_Lookups: catalog lookups resolve rows by id, numeric id, kind, owner, priority, wire, channel and method; absent keys return `None`

/// Catalog lookups resolve rows by id, numeric id, kind, owner, priority,
/// wire, channel and method; absent keys return `None`.
#[test]
fn Fn() {
	let mut Filesystem = BaseChannel();

	Filesystem.Body.ID = ChannelID::New("localFilesystem");

	Filesystem.NoticeID = Filesystem.Body.ID.AsStr().to_string();

	Filesystem.Body.Wire = Wire::TauriIPC;

	Filesystem.Body.NumericID = 1002;

	Filesystem.Body.Kind = ChannelKind::Duplex;

	Filesystem.Body.Methods = vec!["readFile".to_string()];

	Filesystem.Body.Events = vec!["fileChange".to_string()];

	let Catalog = Catalog::New(
		vec![BaseEntry(), EventEntry(), ChannelEntry()],
		vec![BaseChannel(), Filesystem],
	)
	.expect("valid catalog");

	assert_eq!(
		Catalog
			.Entry("ipc:configuration:get")
			.map(|Each| Each.NoticeID.as_str()),
		Some("ipc:configuration:get")
	);

	assert!(Catalog.Entry("missing").is_none());

	assert_eq!(
		Catalog.Channel("configuration").map(|Each| Each.Body.NumericID),
		Some(1001)
	);

	assert!(Catalog.Channel("missing").is_none());

	assert_eq!(
		Catalog.ChannelByNumericID(1002).map(|Each| Each.NoticeID.as_str()),
		Some("localFilesystem")
	);

	assert!(Catalog.ChannelByNumericID(0).is_none());

	assert!(Catalog.ChannelByNumericID(9999).is_none());

	assert_eq!(Catalog.EntriesByKind(Kind::Request).len(), 1);

	assert_eq!(Catalog.EntriesByKind(Kind::Event).len(), 1);

	assert_eq!(Catalog.EntriesByKind(Kind::ChannelCall).len(), 1);

	assert_eq!(Catalog.EntriesByKind(Kind::Notification).len(), 0);

	assert_eq!(Catalog.EntriesByOwner(Plane::Tauri).len(), 2);

	assert_eq!(Catalog.EntriesByOwner(Plane::RendererMain).len(), 1);

	assert_eq!(Catalog.EntriesByOwner(Plane::Contribution).len(), 0);

	assert_eq!(
		Catalog.EntriesByPriority(Priority::ChannelPriorityEnum::High).len(),
		2
	);

	assert_eq!(
		Catalog.EntriesByPriority(Priority::ChannelPriorityEnum::Low).len(),
		1
	);

	assert_eq!(
		Catalog.EntriesByPriority(Priority::ChannelPriorityEnum::Normal).len(),
		0
	);

	assert_eq!(Catalog.EntriesByWire(Wire::TauriChannel).len(), 2);

	assert_eq!(Catalog.EntriesByWire(Wire::TauriEvents).len(), 1);

	assert_eq!(Catalog.EntriesByWire(Wire::gRPCNative).len(), 0);

	assert_eq!(Catalog.EntriesForChannel("configuration").len(), 1);

	assert!(Catalog.EntriesForChannel("missing").is_empty());

	assert_eq!(Catalog.ChannelsByWire(Wire::TauriChannel).len(), 1);

	assert_eq!(Catalog.ChannelsByWire(Wire::TauriIPC).len(), 1);

	assert_eq!(
		Catalog.ChannelForMethod("readFile").map(|Each| Each.NoticeID.as_str()),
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

use Common::{
	IPC::Channel::Priority,
	Transport::{
		Manifest::{
			Entry::{
				Backpressure,
				BackpressureMode,
				Cancellation,
				Channel,
				ChannelID,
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

use super::super::Support::{
	BaseChannel::Fn as BaseChannel,
	BaseEntry::Fn as BaseEntry,
	ChannelEntry::Fn as ChannelEntry,
	EventEntry::Fn as EventEntry,
};
