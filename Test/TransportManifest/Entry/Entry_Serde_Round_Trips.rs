//! # Common::Test::TransportManifest::Entry::Entry_Serde_Round_Trips: The full entry row round-trips through serde with the declared spellings.

/// The full entry row round-trips through serde with the declared spellings.
#[test]
fn Fn() {
	let Original = BaseEntry();

	assert_eq!(Original.NoticeID, Original.Body.ID);

	let Text = serde_json::to_string(&Original.Body).expect("serialize");

	let Parsed: EntryBody = serde_json::from_str(&Text).expect("deserialize");

	assert_eq!(Original.Body, Parsed);

	let Value: serde_json::Value =
		serde_json::from_str(&Text).expect("json value");

	assert_eq!(Value["Priority"], "High");

	assert_eq!(Value["Wire"], "TauriChannel");

	assert_eq!(Value["Transports"][0], "TauriChannel");

	assert_eq!(Value["Kind"], "Request");

	assert_eq!(Value["Direction"], "ClientToHost");

	assert_eq!(Value["Owner"], "Tauri");

	assert!(Value.get("Proxy").is_none());

	assert!(Value.get("ChannelID").is_none());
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

use super::super::Support::{
	BaseChannel::Fn as BaseChannel,
	BaseEntry::Fn as BaseEntry,
	ChannelEntry::Fn as ChannelEntry,
	EventEntry::Fn as EventEntry,
};
