//! # Common::Test::TransportManifest::Support::BaseChannel: A valid call-kind channel row.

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


/// A valid call-kind channel row.
pub(crate) fn Fn() -> Channel {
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
