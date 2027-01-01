//! # Common::Test::TypeSystem::Channel_Projects_Route_And_Delivery: channel projection contract
//!
//! ## Contract
//!
//! - `Channel` is one typed route/transport/delivery model; `Route_Of` and
//!   `Delivery_Of` project the matching typed fields and together cover the
//!   channel's route/delivery slots (L10).
//! - Projections are pure values: repeated projection is equal and mutating a
//!   projection does not mutate the source channel.
//! - `ChannelKind` is closed: labels round-trip, unknown labels refuse, and the
//!   default kind is Channel.

use std::collections::BTreeSet;

use Common::Notice::{
	Channel,
	ChannelKind,
	NoticeChannelDelivery,
	NoticeChannelRoute,
};

#[test]
fn Fn() {

	let mut Value = Channel::default();

	assert_eq!(Value.ChannelKind, ChannelKind::Enum::Channel);

	Value.ChannelKind = ChannelKind::Enum::RequestResponse;

	Value.ChannelID = String::from("ipc:probe");

	Value.Route = String::from("probe/route");

	Value.Table = String::from("ProbeTable");

	Value.Dispatch = String::from("probe.dispatch");

	Value.Policy = String::from("Reply");

	Value.Retention = String::from("Latest");

	Value.Backpressure = String::from("Bounded");

	Value.Ack = String::from("Ack");

	Value.Reply = String::from("Reply");

	Value.Correlation = String::from("Correlation");

	Value.Sequence = 7;

	Value.Wire = String::from("TauriIPC");

	Value.Codec = String::from("JSON");

	Value.Event = String::from("probe.event");

	Value.Message = String::from("probe.message");

	Value.Direction = String::from("ClientToHost");

	Value.Scope = String::from("Session");

	Value.Filter = String::from("filter");

	Value.Subscriber = String::from("subscriber");

	let Route: NoticeChannelRoute = Value.Route_Of();

	assert_eq!(Route.Route, "probe/route");

	assert_eq!(Route.Table, "ProbeTable");

	assert_eq!(Route.Dispatch, "probe.dispatch");

	assert_eq!(Route.Direction, "ClientToHost");

	assert_eq!(Route.Scope, "Session");

	assert_eq!(Route.Filter, "filter");

	assert_eq!(Route.Subscriber, "subscriber");

	let Delivery: NoticeChannelDelivery = Value.Delivery_Of();

	assert_eq!(Delivery.Policy, "Reply");

	assert_eq!(Delivery.Retention, "Latest");

	assert_eq!(Delivery.Backpressure, "Bounded");

	assert_eq!(Delivery.Ack, "Ack");

	assert_eq!(Delivery.Reply, "Reply");

	assert_eq!(Delivery.Correlation, "Correlation");

	assert_eq!(Delivery.Sequence, 7);

	assert_eq!(Delivery.Wire, "TauriIPC");

	assert_eq!(Delivery.Codec, "JSON");

	assert_eq!(Delivery.Event, "probe.event");

	assert_eq!(Delivery.Message, "probe.message");

	assert_eq!(Value.Route_Of(), Route);

	assert_eq!(Value.Delivery_Of(), Delivery);

	let mut Changed = Value.Route_Of();

	Changed.Route = String::from("changed");

	assert_eq!(Value.Route, "probe/route");

	let mut Labels = BTreeSet::new();

	for Kind in ChannelKind::Enum::ALL {
		assert_eq!(ChannelKind::Enum::From_Str(Kind.As_Str()), Some(*Kind));

		assert!(Labels.insert(Kind.As_Str()));
	}

	assert_eq!(ChannelKind::Enum::From_Str(""), None);

	assert_eq!(ChannelKind::Enum::From_Str("Unknown"), None);
}
