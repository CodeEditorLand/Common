//! # Common::Test::TransportManifest::Entry::Priority_Spellings_Round_Trip: The priority lane serializes by name and an unknown lane name is refused.

/// The priority lane serializes by name and an unknown lane name is refused.
#[test]
fn Fn() {
	for (Name, Lane) in [
		("High", Priority::ChannelPriorityEnum::High),
		("Normal", Priority::ChannelPriorityEnum::Normal),
		("Low", Priority::ChannelPriorityEnum::Low),
	] {
		let mut Row = BaseEntry();

		Row.Body.Priority = Lane;

		let Text = serde_json::to_string(&Row.Body).expect("serialize");

		let Parsed: EntryBody =
			serde_json::from_str(&Text).expect("deserialize");

		assert_eq!(Parsed.Priority, Lane);

		assert_eq!(
			serde_json::to_value(&Row.Body).expect("value")["Priority"],
			Name
		);

		assert_eq!(PriorityName(&Lane), Name);

		assert_eq!(PriorityFromName(Name), Some(Lane));
	}

	let mut Value = serde_json::to_value(&BaseEntry().Body).expect("value");

	Value["Priority"] = serde_json::Value::String("Urgent".to_string());

	assert!(serde_json::from_value::<EntryBody>(Value).is_err());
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
