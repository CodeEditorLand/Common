//! # Common::Test::TransportManifest::Compact::Compact_Map_Rows_To_Owned: Compact rows map to the owned rows.

/// Compact entry and channel rows map to the same owned rows as the constructors.
#[test]
fn Fn() {
	let EntryRow = CompactEntry {
		ID: "IPC/example:request",
		Kind: Kind::ChannelCall,
		Direction: Direction::ClientToHost,
		Wire: Wire::TauriIPC,
		Shape: Some(CompactShape {
			Name: "ExampleShape",
			SchemaID: "ExampleSchema",
			Source: ShapeSource::Water,
		}),
		Proxy: Some(CompactProxy {
			ID: "MainThreadExample",
			Interface: "MainThreadExampleShape",
		}),
		Handler: CompactHandler {
			Wire: "example:request",
			Module: "Example::Module",
			Function: "Fn",
		},
		EffectClaim: Some(CompactEffectClaim {
			Domain: "Example",
			Method: "request",
		}),
		ChannelID: Some("IPC/example"),
		Priority: Priority::High,
		Owner: Plane::Tauri,
		Transports: &[Wire::TauriIPC, Wire::gRPCWeb],
	};

	let Entries = Build::Entries::Fn(&[EntryRow]);

	assert_eq!(Entries.len(), 1);

	let Owned = &Entries[0];

	assert_eq!(Owned.ID.as_str(), "IPC/example:request");

	assert_eq!(Owned.Kind, Kind::ChannelCall);

	assert_eq!(Owned.Direction, Direction::ClientToHost);

	assert_eq!(Owned.Wire, Wire::TauriIPC);

	assert_eq!(
		Owned.Shape,
		ShapeRef::New("ExampleShape", "ExampleSchema", ShapeSource::Water)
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

	let EmptyRow = CompactEntry {
		ID: "Handler/example",
		Kind: Kind::Request,
		Direction: Direction::ClientToHost,
		Wire: Wire::TauriIPC,
		Shape: None,
		Proxy: None,
		Handler: CompactHandler {
			Wire: "example",
			Module: "Example::Module",
			Function: "Fn",
		},
		EffectClaim: None,
		ChannelID: None,
		Priority: Priority::Normal,
		Owner: Plane::Tauri,
		Transports: &[Wire::TauriIPC],
	};

	let EmptyEntries = Build::Entries::Fn(&[EmptyRow]);

	assert_eq!(EmptyEntries[0].Shape, ShapeRef::None());

	assert_eq!(EmptyEntries[0].Proxy, None);

	assert_eq!(EmptyEntries[0].EffectClaim, None);

	assert_eq!(EmptyEntries[0].ChannelID, None);

	let ChannelRow = CompactChannel {
		ID: "IPC/example",
		Wire: Wire::TauriIPC,
		NumericID: 0,
		Kind: ChannelKind::Call,
		Methods: &["example:request"],
		Events: &[],
		Proxy: None,
		Handler: None,
	};

	let Channels = Build::Channels::Fn(&[ChannelRow]);

	assert_eq!(Channels.len(), 1);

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
			Channel::Struct as CompactChannel,
			Entry::Struct as CompactEntry,
			Reference::{
				EffectClaim as CompactEffectClaim,
				Handler as CompactHandler,
				Proxy as CompactProxy,
				Shape as CompactShape,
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
