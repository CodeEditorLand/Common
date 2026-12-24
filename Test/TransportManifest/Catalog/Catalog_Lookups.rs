//! # Common::Test::TransportManifest::Catalog::Catalog_Lookups: Catalog lookups resolve rows by id, numeric id, kind, owner, priority,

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

use super::super::Support::BaseChannel::Fn as BaseChannel;
use super::super::Support::BaseEntry::Fn as BaseEntry;
use super::super::Support::ChannelEntry::Fn as ChannelEntry;
use super::super::Support::EventEntry::Fn as EventEntry;

/// Catalog lookups resolve rows by id, numeric id, kind, owner, priority,
/// wire, channel and method; absent keys return `None`.
#[test]
fn Fn() {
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
