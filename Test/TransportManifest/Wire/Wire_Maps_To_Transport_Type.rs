//! # Common::Test::TransportManifest::Wire::Wire_Maps_To_Transport_Type: Every wire maps to the existing transport family and round-trips by name.

/// Every wire maps to the existing transport family and round-trips by name.
#[test]
fn Fn() {

	assert_eq!(Wire::gRPCNative.Type(), Type::TransportMessageEnum::gRPC);

	assert_eq!(Wire::gRPCWeb.Type(), Type::TransportMessageEnum::gRPC);

	assert_eq!(Wire::TauriIPC.Type(), Type::TransportMessageEnum::IPC);

	assert_eq!(Wire::TauriChannel.Type(), Type::TransportMessageEnum::IPC);

	assert_eq!(Wire::TauriEvents.Type(), Type::TransportMessageEnum::IPC);

	assert_eq!(Wire::ElectronIPC.Type(), Type::TransportMessageEnum::IPC);

	assert_eq!(Wire::WebSocket.Type(), Type::TransportMessageEnum::Unknown);

	assert_eq!(Wire::None.Type(), Type::TransportMessageEnum::Unknown);

	assert!(Wire::gRPCNative.IsgRPC());

	assert!(Wire::gRPCWeb.IsgRPC());

	assert!(!Wire::TauriIPC.IsgRPC());

	assert!(Wire::TauriIPC.IsTauri());

	assert!(Wire::TauriChannel.IsTauri());

	assert!(Wire::TauriEvents.IsTauri());

	assert!(!Wire::ElectronIPC.IsTauri());

	assert!(Wire::ElectronIPC.IsConcrete());

	assert!(!Wire::None.IsConcrete());

	for Variant in [
		Wire::gRPCNative,

		Wire::gRPCWeb,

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
