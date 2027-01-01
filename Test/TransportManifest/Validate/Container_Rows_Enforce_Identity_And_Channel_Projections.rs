//! # Common::Test::TransportManifest::Validate::Container_Rows_Enforce_Identity_And_Channel_Projections: Container row contract
//!
//! ## Contract
//!
//! - `EntryRow` and `ChannelRow` are canonical Container rows: `NoticeID`
//!   equals `Body.ID` for every fixture and validates through the Kind hook
//!   (L2).
//! - `Validate::Entries` and `Validate::Channels` enforce the identity
//!   equality: a row whose `NoticeID` differs from its `Body.ID` is refused
//!   (negative control, L2/L7).
//! - The Container `Channel` slot projects through `Route_Of`/`Delivery_Of`
//!   functorially: repeated projections are equal and mutating a projection
//!   never mutates the source channel (L10).
//! - `Entry`/`Channel` aliases are the same Container row types.

#[test]
fn Fn() {
	let Entry = crate::Support::BaseEntry::Fn();

	assert_eq!(Entry.NoticeID, Entry.Body.ID);

	assert!(Entry.Validate().is_ok());

	assert_eq!(
		Entry.Channel.ChannelKind,
		Common::Notice::ChannelKind::Enum::RequestResponse
	);

	assert_eq!(Entry.Channel.ChannelID, Entry.Body.ID);

	assert_eq!(Entry.Channel.Route_Of().Route, Entry.Body.Wire.AsStr());

	assert_eq!(Entry.Channel.Route_Of().Direction, "ClientToHost");

	assert_eq!(Entry.Channel.Delivery_Of().Wire, Entry.Body.Wire.AsStr());

	assert_eq!(Entry.Channel.Delivery_Of().Message, Entry.Body.Handler.Wire);

	assert!(!Entry.Channel.Route_Of().Route.is_empty());

	let _: Common::Transport::Manifest::Entry::EntryRow = Entry.clone();

	let Channel = crate::Support::BaseChannel::Fn();

	assert_eq!(Channel.NoticeID, Channel.Body.ID.AsStr());

	assert!(Channel.Validate().is_ok());

	let _: Common::Transport::Manifest::Entry::ChannelRow = Channel.clone();

	let Channel_Entry = crate::Support::ChannelEntry::Fn();

	assert_eq!(Channel_Entry.NoticeID, Channel_Entry.Body.ID);

	assert!(Channel_Entry.Validate().is_ok());

	assert_eq!(Channel_Entry.Channel.ChannelID, "configuration");

	assert_eq!(
		Channel_Entry.Channel.ChannelKind,
		Common::Notice::ChannelKind::Enum::RequestResponse
	);

	let Event = crate::Support::EventEntry::Fn();

	assert_eq!(Event.NoticeID, Event.Body.ID);

	assert!(Event.Validate().is_ok());

	assert_eq!(
		Event.Channel.ChannelKind,
		Common::Notice::ChannelKind::Enum::Event
	);

	assert_eq!(Event.Channel.Route_Of().Direction, "HostToClient");

	assert_eq!(Event.Channel.Delivery_Of().Event, Event.Body.Handler.Wire);

	assert_eq!(Event.Channel.Delivery_Of().Message, Event.Body.Handler.Wire);

	let mut Mismatched_Entry = crate::Support::BaseEntry::Fn();

	Mismatched_Entry.NoticeID = String::from("other:entry");

	assert!(
		Common::Transport::Manifest::Validate::Entries(&[Mismatched_Entry])
			.is_err(),
		"entry NoticeID must equal Body.ID"
	);

	let mut Mismatched_Channel = crate::Support::BaseChannel::Fn();

	Mismatched_Channel.NoticeID = String::from("other:channel");

	assert!(
		Common::Transport::Manifest::Validate::Channels(&[Mismatched_Channel])
			.is_err(),
		"channel NoticeID must equal Body.ID"
	);

	let mut Populated = crate::Support::BaseEntry::Fn();

	Populated.Channel.ChannelID = String::from("ipc:configuration:get");

	Populated.Channel.Route = String::from("ipc/configuration/get");

	Populated.Channel.Table = String::from("TransportManifest");

	Populated.Channel.Dispatch = String::from("TransportManifest");

	Populated.Channel.Direction = String::from("ClientToHost");

	Populated.Channel.Scope = String::from("Transport");

	Populated.Channel.Filter = String::from("filter");

	Populated.Channel.Subscriber = String::from("subscriber");

	Populated.Channel.Policy = String::from("TransportManifest");

	Populated.Channel.Retention = String::from("Latest");

	Populated.Channel.Backpressure = String::from("TransportManifest");

	Populated.Channel.Ack = String::from("Ack");

	Populated.Channel.Reply = String::from("Reply");

	Populated.Channel.Correlation = String::from("Correlation");

	Populated.Channel.Sequence = 7;

	Populated.Channel.Wire = String::from("TauriChannel");

	Populated.Channel.Codec = String::from("TransportManifest");

	Populated.Channel.Event = String::from("changed");

	Populated.Channel.Message = String::from("get");

	let Route = Populated.Channel.Route_Of();

	assert_eq!(Route.Route, "ipc/configuration/get");

	assert_eq!(Route.Table, "TransportManifest");

	assert_eq!(Route.Dispatch, "TransportManifest");

	assert_eq!(Route.Direction, "ClientToHost");

	assert_eq!(Route.Scope, "Transport");

	assert_eq!(Route.Filter, "filter");

	assert_eq!(Route.Subscriber, "subscriber");

	let Delivery = Populated.Channel.Delivery_Of();

	assert_eq!(Delivery.Policy, "TransportManifest");

	assert_eq!(Delivery.Retention, "Latest");

	assert_eq!(Delivery.Backpressure, "TransportManifest");

	assert_eq!(Delivery.Ack, "Ack");

	assert_eq!(Delivery.Reply, "Reply");

	assert_eq!(Delivery.Correlation, "Correlation");

	assert_eq!(Delivery.Sequence, 7);

	assert_eq!(Delivery.Wire, "TauriChannel");

	assert_eq!(Delivery.Codec, "TransportManifest");

	assert_eq!(Delivery.Event, "changed");

	assert_eq!(Delivery.Message, "get");

	assert_eq!(Populated.Channel.Route_Of(), Route);

	assert_eq!(Populated.Channel.Delivery_Of(), Delivery);

	let mut Changed = Populated.Channel.Route_Of();

	Changed.Route = String::from("changed");

	assert_eq!(Populated.Channel.Route_Of().Route, "ipc/configuration/get");

	let mut Changed_Delivery = Populated.Channel.Delivery_Of();

	Changed_Delivery.Message = String::from("changed");

	assert_eq!(Populated.Channel.Delivery_Of().Message, "get");

	let Built = Common::Transport::Manifest::Entry::Build_Channel_Row(
		Channel.NoticeID.clone(),
		Channel.Body.clone(),
	);

	assert_eq!(
		Built.Channel.ChannelKind,
		Common::Notice::ChannelKind::Enum::RequestResponse
	);

	assert_eq!(Built.Channel.ChannelID, Built.NoticeID);

	let Built_Route = Common::Transport::Manifest::Entry::Route_Of(&Built);

	let Built_Delivery =
		Common::Transport::Manifest::Entry::Delivery_Of(&Built);

	assert!(!Built_Route.Route.is_empty());

	assert!(!Built_Delivery.Wire.is_empty());

	assert_eq!(Built_Route.Route, Built.Body.Wire.AsStr());

	assert_eq!(Built_Delivery.Wire, Built.Body.Wire.AsStr());

	assert_eq!(Built_Delivery.Message, Built.Body.Methods.join(","));

	assert_eq!(Built_Route, Built.Channel.Route_Of());

	assert_eq!(Built_Delivery, Built.Channel.Delivery_Of());

	assert_eq!(Built_Route.Route, Built.Channel.Route);

	assert_eq!(Built_Delivery.Message, Built.Channel.Message);
}
