//! # Common::Test::TransportManifest::Wire::Plane_Round_Trips: Every plane round-trips by name and an unknown plane is refused.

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

/// Every plane round-trips by name and an unknown plane is refused.
#[test]
fn Fn() {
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
