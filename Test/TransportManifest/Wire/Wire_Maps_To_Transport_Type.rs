//! # Common::Test::TransportManifest::Wire::Wire_Maps_To_Transport_Type: Every wire maps to the existing transport family and round-trips by name.

/// Every wire maps to the existing transport family and round-trips by name.
#[test]
fn Fn() {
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
