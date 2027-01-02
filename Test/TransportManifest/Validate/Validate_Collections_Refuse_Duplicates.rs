//! # Common::Test::TransportManifest::Validate::Validate_Collections_Refuse_Duplicates: collection validation refuses duplicate entry ids, channel ids and non-zero numeric channel ids; zero numeric ids may repeat

/// Collection validation refuses duplicate entry ids, channel ids and non-zero
/// numeric channel ids; zero numeric ids may repeat.
#[test]
fn Fn() {
	assert!(
		Validate::Entries(&[BaseEntry(), EventEntry(), ChannelEntry()]).is_ok()
	);

	assert!(Validate::Entries(&[BaseEntry(), BaseEntry()]).is_err());

	let First = BaseChannel();

	let mut Second = BaseChannel();

	Second.Body.ID = ChannelID::New("configurationTwo");

	Second.NoticeID = Second.Body.ID.AsStr().to_string();

	Second.Body.NumericID = 1002;

	assert!(Validate::Channels(&[First.clone(), Second.clone()]).is_ok());

	let mut DuplicateID = First.clone();

	DuplicateID.Body.NumericID = 2002;

	assert!(Validate::Channels(&[First.clone(), DuplicateID]).is_err());

	let mut DuplicateNumeric = First.clone();

	DuplicateNumeric.Body.ID = ChannelID::New("configurationTwo");

	DuplicateNumeric.NoticeID = DuplicateNumeric.Body.ID.AsStr().to_string();

	assert!(Validate::Channels(&[First.clone(), DuplicateNumeric]).is_err());

	let mut ZeroOne = First.clone();

	ZeroOne.Body.NumericID = 0;

	let mut ZeroTwo = First.clone();

	ZeroTwo.Body.ID = ChannelID::New("configurationTwo");

	ZeroTwo.NoticeID = ZeroTwo.Body.ID.AsStr().to_string();

	ZeroTwo.Body.NumericID = 0;

	assert!(Validate::Channels(&[ZeroOne, ZeroTwo]).is_ok());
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
