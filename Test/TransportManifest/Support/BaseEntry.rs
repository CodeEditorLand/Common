//! # Common::Test::TransportManifest::Support::BaseEntry: A valid request row used as the mutation base.

/// A valid request row used as the mutation base.
pub(crate) fn Fn() -> Entry {
	let ID = "ipc:configuration:get".to_string();

	Common::Transport::Manifest::Entry::Build_Entry_Row(
		ID.clone(),
		EntryBody {
			ID,

			Kind: Kind::Request,

			Direction: Direction::ClientToHost,

			Wire: Wire::TauriChannel,

			Shape: ShapeRef::New(
				"ConfigurationGet",
				"rest:configuration:get",
				ShapeSource::Rest,
			),

			Proxy: None,

			Handler: HandlerRef::New(
				"configuration:get",
				"Configuration::Get",
				"Fn",
			),

			EffectClaim: Some(EffectClaimRef::New(
				"Configuration",
				"configuration:get",
			)),

			ChannelID: None,

			Cancellation: Cancellation::Operation("$cancel"),

			Priority: Priority::ChannelPriorityEnum::High,

			Owner: Plane::Tauri,

			Transports: vec![Wire::TauriChannel, Wire::gRPCNative],
		},
	)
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
				EntryBody,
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
