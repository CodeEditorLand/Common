//! # Common::Test::TransportManifest::Entry::Priority_Spellings_Round_Trip: The priority lane serializes by name and an unknown lane name is refused.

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

/// The priority lane serializes by name and an unknown lane name is refused.
#[test]
fn Fn() {
	for (Name, Lane) in [
		("High", Priority::Enum::High),
		("Normal", Priority::Enum::Normal),
		("Low", Priority::Enum::Low),
	] {
		let mut Row = BaseEntry();

		Row.Priority = Lane;

		let Text = serde_json::to_string(&Row).expect("serialize");

		let Parsed:Entry = serde_json::from_str(&Text).expect("deserialize");

		assert_eq!(Parsed.Priority, Lane);

		assert_eq!(
			serde_json::to_value(&Row).expect("value")["Priority"],
			Name
		);

		assert_eq!(PriorityName(&Lane), Name);

		assert_eq!(PriorityFromName(Name), Some(Lane));
	}

	let mut Value = serde_json::to_value(BaseEntry()).expect("value");

	Value["Priority"] = serde_json::Value::String("Urgent".to_string());

	assert!(serde_json::from_value::<Entry>(Value).is_err());
}
