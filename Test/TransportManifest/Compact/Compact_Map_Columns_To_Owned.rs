//! # Common::Test::TransportManifest::Compact::Compact_Map_Columns_To_Owned: Packed columns map to the owned rows.

/// Packed entry and channel columns map to the same owned rows as the
/// constructors, with index 0 carrying the absent optional value.
#[test]
fn Fn() {

	let EntryColumns = CompactEntryColumns {
		Strings:&[
			"",

			"IPC/example:request",

			"ExampleShape",

			"ExampleSchema",

			"MainThreadExample",

			"MainThreadExampleShape",

			"example:request",

			"Example::Module",

			"Fn",

			"Example",

			"request",

			"IPC/example",

			"Handler/example",

			"example",
		],

		ID:&[1, 12],

		Kind:&[Kind::ChannelCall, Kind::Request],

		Direction:&[Direction::ClientToHost, Direction::ClientToHost],

		Wire:&[Wire::TauriIPC, Wire::TauriIPC],

		ShapeSource:&[ShapeSource::Protocol, ShapeSource::None],

		ShapeName:&[2, 0],

		ShapeSchemaID:&[3, 0],

		ProxyID:&[4, 0],

		ProxyInterface:&[5, 0],

		HandlerWire:&[6, 13],

		HandlerModule:&[7, 7],

		HandlerFunction:&[8, 8],

		EffectClaimDomain:&[9, 0],

		EffectClaimMethod:&[10, 0],

		ChannelID:&[11, 0],

		Priority:&[Priority::High, Priority::Normal],

		Owner:&[Plane::Tauri, Plane::Tauri],

		TransportStart:&[0, 2, 3],

		Transports:&[Wire::TauriIPC, Wire::gRPCWeb, Wire::TauriIPC],
	};

	let Entries = Build::Entries::Fn(&EntryColumns);

	assert_eq!(Entries.len(), 2);

	let Owned = &Entries[0];

	assert_eq!(Owned.ID.as_str(), "IPC/example:request");

	assert_eq!(Owned.Kind, Kind::ChannelCall);

	assert_eq!(Owned.Direction, Direction::ClientToHost);

	assert_eq!(Owned.Wire, Wire::TauriIPC);

	assert_eq!(
		Owned.Shape,

		ShapeRef::New("ExampleShape", "ExampleSchema", ShapeSource::Protocol)
	);

	assert_eq!(
		Owned.Proxy,

		Some(ProxyRef::New("MainThreadExample", "MainThreadExampleShape"))
	);

	assert_eq!(
		Owned.Handler,

		HandlerRef::New("example:request", "Example::Module", "Fn")
	);

	assert_eq!(
		Owned.EffectClaim,

		Some(EffectClaimRef::New("Example", "request"))
	);

	assert_eq!(Owned.ChannelID, Some(ChannelID::New("IPC/example")));

	assert_eq!(Owned.Cancellation, Cancellation::None());

	assert_eq!(Owned.Priority, Priority::High);

	assert_eq!(Owned.Owner, Plane::Tauri);

	assert_eq!(Owned.Transports, vec![Wire::TauriIPC, Wire::gRPCWeb]);

	let Empty = &Entries[1];

	assert_eq!(Empty.ID.as_str(), "Handler/example");

	assert_eq!(Empty.Kind, Kind::Request);

	assert_eq!(Empty.Shape, ShapeRef::None());

	assert_eq!(Empty.Proxy, None);

	assert_eq!(Empty.EffectClaim, None);

	assert_eq!(Empty.ChannelID, None);

	assert_eq!(
		Empty.Handler,

		HandlerRef::New("example", "Example::Module", "Fn")
	);

	assert_eq!(Empty.Priority, Priority::Normal);

	assert_eq!(Empty.Transports, vec![Wire::TauriIPC]);

	let ChannelColumns = CompactChannelColumns {
		Strings:&[
			"",

			"IPC/example",

			"example:request",

			"MainThreadExample",

			"MainThreadExampleShape",

			"$sample",

			"$onSample",

			"Example::Module",

			"Fn",
		],

		ID:&[1, 3],

		Wire:&[Wire::TauriIPC, Wire::TauriIPC],

		NumericID:&[0, 7],

		Kind:&[ChannelKind::Call, ChannelKind::Call],

		MethodStart:&[0, 1, 2],

		Methods:&[2, 5],

		EventStart:&[0, 0, 1],

		Events:&[6],

		ProxyID:&[0, 3],

		ProxyInterface:&[0, 4],

		HandlerWire:&[0, 2],

		HandlerModule:&[0, 7],

		HandlerFunction:&[0, 8],
	};

	let Channels = Build::Channels::Fn(&ChannelColumns);

	assert_eq!(Channels.len(), 2);

	let OwnedChannel = &Channels[0];

	assert_eq!(OwnedChannel.ID, ChannelID::New("IPC/example"));

	assert_eq!(OwnedChannel.Wire, Wire::TauriIPC);

	assert_eq!(OwnedChannel.NumericID, 0);

	assert_eq!(OwnedChannel.Kind, ChannelKind::Call);

	assert_eq!(OwnedChannel.Methods, vec![String::from("example:request")]);

	assert_eq!(OwnedChannel.Events, Vec::<String>::new());

	assert_eq!(OwnedChannel.Proxy, None);

	assert_eq!(OwnedChannel.Handler, None);

	assert_eq!(OwnedChannel.Cancellation, Cancellation::None());

	assert_eq!(OwnedChannel.Backpressure, Backpressure::None());

	assert_eq!(OwnedChannel.Reconnect, Reconnect::None());

	let FullChannel = &Channels[1];

	assert_eq!(FullChannel.ID, ChannelID::New("MainThreadExample"));

	assert_eq!(FullChannel.NumericID, 7);

	assert_eq!(FullChannel.Methods, vec![String::from("$sample")]);

	assert_eq!(FullChannel.Events, vec![String::from("$onSample")]);

	assert_eq!(
		FullChannel.Proxy,

		Some(ProxyRef::New("MainThreadExample", "MainThreadExampleShape"))
	);

	assert_eq!(
		FullChannel.Handler,

		Some(HandlerRef::New("example:request", "Example::Module", "Fn"))
	);
}

use Common::{
	IPC::Channel::Priority,
	Transport::Manifest::Entry::{
		Backpressure,
		Cancellation,
		ChannelID,
		ChannelKind,
		Compact::{
			Build,
			Columns::{
				Channel::Struct as CompactChannelColumns,
				Entry::Struct as CompactEntryColumns,
			},
		},
		Direction,
		EffectClaimRef,
		HandlerRef,
		Kind,
		Plane,
		ProxyRef,
		Reconnect,
		ShapeRef,
		ShapeSource,
		Wire,
	},
};
