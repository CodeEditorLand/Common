//! # Surface::Channel: Notice Channel supporting types and closed taxonomy
//!
//! ## Contract
//!
//! - Reuses the single core Notice Channel model: crate::Notice::{Channel,
//!   ChannelKind, ChannelID, ChannelKey, ChannelSubject, ChannelNotice,
//!   NoticeChannel, Route, Table, Dispatch, Policy, Filter, Subscriber,
//!   Direction, Scope, Correlation, Sequence, Retention, Backpressure, Ack,
//!   Reply, Wire, Codec, Event, Message}; no second Channel struct or
//!   ChannelKind enum exists.
//! - Closed supporting label families: ChannelDirection, ChannelScope,
//!   ChannelRetention, ChannelBackpressure, ChannelAck, ChannelDispatch,
//!   ChannelPolicy, ChannelFilter, ChannelSubscriber, ChannelCodec,
//!   ChannelTable; each exposes ALL/As_Str/From_Str.
//! - From_Descriptor_Row derives one core Notice Channel from a canonical
//!   Common::Surface::Descriptor::Struct (no hand-maintained channel table):
//!   ChannelKind from surface kind/pattern/family, ChannelID from descriptor
//!   ID, Route from Shape/Member, Table=Descriptor, Dispatch/Policy/Filter/
//!   Subscriber/Direction/Scope/Correlation/Sequence/Retention/Backpressure/
//!   Ack/ Reply/Wire/Codec/Event/Message from the closed families and
//!   descriptor labels; Rows_From_Descriptors projects a canonical row set.
//! - Validate checks closed labels and non-empty identity; Families() proves
//!   every closed family and core ChannelKind round-trips.
//! - MUST stay in-memory typed taxonomy over the single Schema/Instance/Notice
//!   primitive; never a second primitive or hand-maintained channel registry.
//!
//! ## Limits
//!
//! - Taxonomy and descriptor projection only; upstream channel derivation stays
//!   with Rest facts/DeriveTransport and core Notice Channel generic wiring is
//!   task-180/task-194 core owner.

pub use crate::Notice::{
	Channel,
	ChannelID,
	ChannelKey,
	ChannelNotice,
	ChannelSubject,
	NoticeChannel,
};
/// Closed core Notice channel kind enum (re-exported without colliding
/// with the core ChannelKind alias name).
pub use crate::Notice::ChannelKind::Enum as ChannelKindEnum;

// Closed channel direction family (core Notice Channel.Direction label).

Carrier::Define_Closed_Module!(
	ChannelDirection,
	Default = ClientToHost,
	ClientToHost,
	HostToClient,
	Bidirectional,
	Local
);

// Closed channel scope family (core Notice Channel.Scope label).

Carrier::Define_Closed_Module!(
	ChannelScope,
	Default = Session,
	Session,
	Window,
	Global,
	Stateless,
	Process,
	Profile
);

// Closed channel retention family.

Carrier::Define_Closed_Module!(
	ChannelRetention,
	Default = Session,
	Ephemeral,
	Session,
	Durable,
	Persistent
);

// Closed channel backpressure family.

Carrier::Define_Closed_Module!(
	ChannelBackpressure,
	Default = Buffer,
	Block,
	Drop,
	Buffer,
	Latest,
	Reject
);

// Closed channel acknowledgement family.

Carrier::Define_Closed_Module!(
	ChannelAck,
	Default = None,
	None,
	Reply,
	Ack,
	Receipt,
	Idempotent
);

// Closed channel dispatch family.

Carrier::Define_Closed_Module!(
	ChannelDispatch,
	Default = Router,
	Direct,
	Router,
	Broadcast,
	PubSub,
	Queue,
	Fanout
);

// Closed channel policy family.

Carrier::Define_Closed_Module!(
	ChannelPolicy,
	Default = Owned,
	Owned,
	Borrowed,
	Bounded,
	AppendOnly,
	Versioned,
	Disabled
);

// Closed channel filter family.

Carrier::Define_Closed_Module!(
	ChannelFilter,
	Default = None,
	None,
	Origin,
	Capability,
	Owner,
	Pattern,
	Route
);

// Closed channel subscriber family.

Carrier::Define_Closed_Module!(
	ChannelSubscriber,
	Default = Renderer,
	Renderer,
	Mountain,
	Node,
	External,
	Maintain,
	Rest,
	ExtensionHost,
	Webview
);

// Closed channel codec family.

Carrier::Define_Closed_Module!(
	ChannelCodec,
	Default = HostedBoundary,
	Identity,
	HostedBoundary,
	CrossLanguage,
	Compressed,
	Wire,
	Disk
);

// Closed channel table family.

Carrier::Define_Closed_Module!(
	ChannelTable,
	Default = Descriptor,
	Descriptor,
	Derived,
	Upstream,
	InMemory
);

/// Default surface kind for one core Notice channel kind.
pub fn Surface_Kind(Kind: ChannelKindEnum) -> crate::Surface::Kind::Enum {
	use crate::Surface::Kind::Enum as KindEnum;

	match Kind {
		ChannelKindEnum::WindIpc
		| ChannelKindEnum::SkyEvent
		| ChannelKindEnum::Route
		| ChannelKindEnum::Endpoint
		| ChannelKindEnum::Topic
		| ChannelKindEnum::Channel => KindEnum::HostBoundaryIPC,

		ChannelKindEnum::MainThreadProtocol
		| ChannelKindEnum::ExtHostRpc
		| ChannelKindEnum::Event
		| ChannelKindEnum::Signal
		| ChannelKindEnum::Notification
		| ChannelKindEnum::RequestResponse => KindEnum::MainThreadProtocol,

		ChannelKindEnum::WebviewMessage | ChannelKindEnum::Stream => {
			KindEnum::WorkbenchService
		},

		ChannelKindEnum::ExternalProtocol => KindEnum::ExternalProtocol,

		ChannelKindEnum::Command => KindEnum::Contribution,

		ChannelKindEnum::Local
		| ChannelKindEnum::InProcess
		| ChannelKindEnum::Callback => KindEnum::UserInterfaceLocalOnly,
	}
}

/// Default surface pattern for one core Notice channel kind.
pub fn Pattern(Kind: ChannelKindEnum) -> crate::Surface::Pattern::Enum {
	use crate::Surface::Pattern::Enum as PatternEnum;

	match Kind {
		ChannelKindEnum::WindIpc
		| ChannelKindEnum::ExtHostRpc
		| ChannelKindEnum::MainThreadProtocol
		| ChannelKindEnum::Endpoint
		| ChannelKindEnum::RequestResponse
		| ChannelKindEnum::Channel => PatternEnum::RequestResponse,

		ChannelKindEnum::SkyEvent
		| ChannelKindEnum::Event
		| ChannelKindEnum::Signal
		| ChannelKindEnum::Topic => PatternEnum::Event,

		ChannelKindEnum::WebviewMessage => PatternEnum::WebviewMessage,

		ChannelKindEnum::ExternalProtocol => PatternEnum::ExternalProtocol,

		ChannelKindEnum::Command | ChannelKindEnum::Route => {
			PatternEnum::Command
		},

		ChannelKindEnum::Stream => PatternEnum::Stream,

		ChannelKindEnum::Local | ChannelKindEnum::InProcess => {
			PatternEnum::LocalOnly
		},

		ChannelKindEnum::Callback => PatternEnum::Callback,

		ChannelKindEnum::Notification => PatternEnum::Notification,
	}
}

/// Default owning plane label for one core Notice channel kind.
pub fn Authority(Kind: ChannelKindEnum) -> &'static str {
	match Kind {
		ChannelKindEnum::WindIpc
		| ChannelKindEnum::SkyEvent
		| ChannelKindEnum::WebviewMessage
		| ChannelKindEnum::Route
		| ChannelKindEnum::Endpoint
		| ChannelKindEnum::Topic
		| ChannelKindEnum::Channel => "Mountain",

		ChannelKindEnum::MainThreadProtocol
		| ChannelKindEnum::ExtHostRpc
		| ChannelKindEnum::Event
		| ChannelKindEnum::Command
		| ChannelKindEnum::Signal
		| ChannelKindEnum::Notification
		| ChannelKindEnum::InProcess
		| ChannelKindEnum::Callback
		| ChannelKindEnum::RequestResponse => "StockRenderer",

		ChannelKindEnum::ExternalProtocol => "External",

		ChannelKindEnum::Stream => "Node",

		ChannelKindEnum::Local => "StockRenderer",
	}
}

/// Default direction for one core Notice channel kind.
pub fn Direction(Kind: ChannelKindEnum) -> ChannelDirection::Enum {
	use ChannelDirection::Enum as DirectionEnum;

	match Kind {
		ChannelKindEnum::Event
		| ChannelKindEnum::SkyEvent
		| ChannelKindEnum::Signal
		| ChannelKindEnum::Notification => DirectionEnum::HostToClient,

		ChannelKindEnum::InProcess
		| ChannelKindEnum::Callback
		| ChannelKindEnum::Local => DirectionEnum::Local,

		ChannelKindEnum::Stream
		| ChannelKindEnum::WebviewMessage
		| ChannelKindEnum::ExternalProtocol
		| ChannelKindEnum::Topic => DirectionEnum::Bidirectional,

		_ => DirectionEnum::ClientToHost,
	}
}

/// Default scope for one core Notice channel kind.
pub fn Scope(Kind: ChannelKindEnum) -> ChannelScope::Enum {
	use ChannelScope::Enum as ScopeEnum;

	match Kind {
		ChannelKindEnum::WindIpc
		| ChannelKindEnum::SkyEvent
		| ChannelKindEnum::Route
		| ChannelKindEnum::Endpoint
		| ChannelKindEnum::Topic
		| ChannelKindEnum::Command
		| ChannelKindEnum::Channel => ScopeEnum::Window,

		ChannelKindEnum::InProcess
		| ChannelKindEnum::Signal
		| ChannelKindEnum::Local => ScopeEnum::Stateless,

		ChannelKindEnum::ExternalProtocol => ScopeEnum::Process,

		_ => ScopeEnum::Session,
	}
}

/// Default retention for one core Notice channel kind.
pub fn Retention(Kind: ChannelKindEnum) -> ChannelRetention::Enum {
	use ChannelRetention::Enum as RetentionEnum;

	match Kind {
		ChannelKindEnum::Stream | ChannelKindEnum::Topic => {
			RetentionEnum::Session
		},

		ChannelKindEnum::Command | ChannelKindEnum::Event => {
			RetentionEnum::Durable
		},

		ChannelKindEnum::InProcess
		| ChannelKindEnum::Signal
		| ChannelKindEnum::Callback
		| ChannelKindEnum::Local => RetentionEnum::Ephemeral,

		_ => RetentionEnum::Session,
	}
}

/// Default backpressure policy for one core Notice channel kind.
pub fn Backpressure(Kind: ChannelKindEnum) -> ChannelBackpressure::Enum {
	use ChannelBackpressure::Enum as BackpressureEnum;

	match Kind {
		ChannelKindEnum::Stream | ChannelKindEnum::Topic => {
			BackpressureEnum::Latest
		},

		ChannelKindEnum::Event
		| ChannelKindEnum::SkyEvent
		| ChannelKindEnum::Signal => BackpressureEnum::Drop,

		ChannelKindEnum::Command
		| ChannelKindEnum::WindIpc
		| ChannelKindEnum::ExternalProtocol => BackpressureEnum::Reject,

		_ => BackpressureEnum::Buffer,
	}
}

/// Default acknowledgement policy for one core Notice channel kind.
pub fn Ack(Kind: ChannelKindEnum) -> ChannelAck::Enum {
	use ChannelAck::Enum as AckEnum;

	match Kind {
		ChannelKindEnum::WindIpc
		| ChannelKindEnum::ExternalProtocol
		| ChannelKindEnum::MainThreadProtocol
		| ChannelKindEnum::ExtHostRpc
		| ChannelKindEnum::Endpoint
		| ChannelKindEnum::RequestResponse => AckEnum::Reply,

		ChannelKindEnum::Command => AckEnum::Receipt,

		ChannelKindEnum::Stream | ChannelKindEnum::Topic => AckEnum::Idempotent,

		ChannelKindEnum::Event
		| ChannelKindEnum::SkyEvent
		| ChannelKindEnum::Signal
		| ChannelKindEnum::Notification
		| ChannelKindEnum::InProcess
		| ChannelKindEnum::Callback
		| ChannelKindEnum::Local => AckEnum::None,

		ChannelKindEnum::WebviewMessage
		| ChannelKindEnum::Route
		| ChannelKindEnum::Channel => AckEnum::Ack,
	}
}

/// Default dispatch mode for one core Notice channel kind.
pub fn Dispatch(Kind: ChannelKindEnum) -> ChannelDispatch::Enum {
	use ChannelDispatch::Enum as DispatchEnum;

	match Kind {
		ChannelKindEnum::SkyEvent
		| ChannelKindEnum::Event
		| ChannelKindEnum::Signal
		| ChannelKindEnum::Topic => DispatchEnum::PubSub,

		ChannelKindEnum::Notification => DispatchEnum::Broadcast,

		ChannelKindEnum::Stream => DispatchEnum::Queue,

		ChannelKindEnum::Command
		| ChannelKindEnum::Route
		| ChannelKindEnum::Endpoint
		| ChannelKindEnum::Channel => DispatchEnum::Router,

		ChannelKindEnum::InProcess
		| ChannelKindEnum::Callback
		| ChannelKindEnum::Local => DispatchEnum::Direct,

		_ => DispatchEnum::Router,
	}
}

/// Classifies a canonical descriptor row into a core Notice channel kind.
pub fn Classify(Row: &crate::Surface::Descriptor::Struct) -> ChannelKindEnum {
	use crate::Surface::{Kind::Enum as Kind, Pattern::Enum as PatternEnum};

	if Row.Family == "SkyEvent" || Row.Shape == "SkyEvent" {
		return ChannelKindEnum::SkyEvent;
	}

	if Row.Family == "Channel" || Row.Shape == "Channel" {
		return match Row.Kind {
			Kind::MainThreadProtocol => ChannelKindEnum::MainThreadProtocol,

			Kind::ExternalProtocol => ChannelKindEnum::ExternalProtocol,

			_ => ChannelKindEnum::WindIpc,
		};
	}

	if Row.Family == "MainThreadProtocol"
		|| Row.Kind == Kind::MainThreadProtocol
	{
		return match Row.Pattern {
			PatternEnum::Event => ChannelKindEnum::Event,

			PatternEnum::Stream => ChannelKindEnum::Stream,

			_ => ChannelKindEnum::MainThreadProtocol,
		};
	}

	if Row.Kind == Kind::HostBoundaryIPC {
		return ChannelKindEnum::WindIpc;
	}

	if Row.Kind == Kind::ExternalProtocol {
		return ChannelKindEnum::ExternalProtocol;
	}

	if Row.Kind == Kind::Contribution {
		return ChannelKindEnum::Command;
	}

	if Row.Kind == Kind::Provider
		|| Row.Kind == Kind::ObjectHandle
		|| Row.Kind == Kind::State
	{
		return ChannelKindEnum::Route;
	}

	match Row.Pattern {
		PatternEnum::WebviewMessage => ChannelKindEnum::WebviewMessage,

		PatternEnum::Stream => ChannelKindEnum::Stream,

		PatternEnum::Event => ChannelKindEnum::Event,

		PatternEnum::Command => ChannelKindEnum::Command,

		PatternEnum::Notification => ChannelKindEnum::Notification,

		PatternEnum::Callback => ChannelKindEnum::Callback,

		PatternEnum::ExternalProtocol => ChannelKindEnum::ExternalProtocol,

		PatternEnum::LocalOnly | PatternEnum::Derivation => {
			ChannelKindEnum::InProcess
		},

		PatternEnum::RequestResponse => {
			match Row.Kind {
				Kind::ExtensionAPI => ChannelKindEnum::ExtHostRpc,

				_ => ChannelKindEnum::Endpoint,
			}
		},

		PatternEnum::ProviderRegistration
		| PatternEnum::ObjectHandle
		| PatternEnum::StateSnapshot
		| PatternEnum::Effect => ChannelKindEnum::Route,
	}
}

/// Derives one core Notice Channel from a canonical SurfaceDescriptor row.
pub fn From_Descriptor_Row(
	Row: &crate::Surface::Descriptor::Struct,
) -> Channel {
	let Kind = Classify(Row);

	let Owner = match Row.Owner.trim().is_empty() {
		true => Authority(Kind).to_string(),

		false => Row.Owner.clone(),
	};

	let Direction_Label = match ChannelDirection::Enum::From_Str(&Row.Direction)
	{
		Some(Value) => Value,

		None => Direction(Kind),
	};

	let Scope_Label = match ChannelScope::Enum::From_Str(&Row.SessionScope) {
		Some(Value) => Value,

		None => Scope(Kind),
	};

	let Codec_Label = Codec_Of(&Row.Codec);

	Channel {
		ChannelKind: Kind,

		ChannelID: Row.ID.clone(),

		Route: format!("{}/{}", Row.Shape, Row.Member),

		Table: ChannelTable::Enum::Descriptor.As_Str().to_string(),

		Dispatch: Dispatch(Kind).As_Str().to_string(),

		Policy: ChannelPolicy::Enum::Owned.As_Str().to_string(),

		Filter: ChannelFilter::Enum::None.As_Str().to_string(),

		Subscriber: Subscriber_Of(&Owner).As_Str().to_string(),

		Direction: Direction_Label.As_Str().to_string(),

		Scope: Scope_Label.As_Str().to_string(),

		Correlation: Row.Provenance.clone(),

		Sequence: 0,

		Retention: Retention(Kind).As_Str().to_string(),

		Backpressure: Backpressure(Kind).As_Str().to_string(),

		Ack: Ack(Kind).As_Str().to_string(),

		Reply: Row.ReplyPolicy.clone(),

		Wire: Row.Codec.clone(),

		Codec: Codec_Label.As_Str().to_string(),

		Event: Row.Event.clone(),

		Message: Row.TypeSignature.clone(),

		Priority: String::new(),

		Ordering: String::new(),

		Compression: String::new(),

		Transport_Hint: String::new(),
	}
}

/// Projects a canonical descriptor row set into core Notice Channel rows.
pub fn Rows_From_Descriptors(
	Rows: &[crate::Surface::Descriptor::Struct],
) -> Vec<Channel> {
	Rows.iter().map(From_Descriptor_Row).collect()
}

/// Validates one Notice Channel row against the closed families.
pub fn Validate(Channel: &Channel) -> Result<(), String> {
	if Channel.ChannelID.trim().is_empty() {
		return Err(String::from("channel: ChannelID must not be empty"));
	}

	if Channel.Route.trim().is_empty() {
		return Err(format!(
			"channel {}: Route must not be empty",
			Channel.ChannelID
		));
	}

	if ChannelDirection::Enum::From_Str(&Channel.Direction).is_none() {
		return Err(format!(
			"channel {}: direction {} is not in the closed family",
			Channel.ChannelID, Channel.Direction
		));
	}

	if ChannelScope::Enum::From_Str(&Channel.Scope).is_none() {
		return Err(format!(
			"channel {}: scope {} is not in the closed family",
			Channel.ChannelID, Channel.Scope
		));
	}

	if ChannelRetention::Enum::From_Str(&Channel.Retention).is_none() {
		return Err(format!(
			"channel {}: retention {} is not in the closed family",
			Channel.ChannelID, Channel.Retention
		));
	}

	if ChannelBackpressure::Enum::From_Str(&Channel.Backpressure).is_none() {
		return Err(format!(
			"channel {}: backpressure {} is not in the closed family",
			Channel.ChannelID, Channel.Backpressure
		));
	}

	if ChannelAck::Enum::From_Str(&Channel.Ack).is_none() {
		return Err(format!(
			"channel {}: ack {} is not in the closed family",
			Channel.ChannelID, Channel.Ack
		));
	}

	if ChannelDispatch::Enum::From_Str(&Channel.Dispatch).is_none() {
		return Err(format!(
			"channel {}: dispatch {} is not in the closed family",
			Channel.ChannelID, Channel.Dispatch
		));
	}

	if ChannelPolicy::Enum::From_Str(&Channel.Policy).is_none() {
		return Err(format!(
			"channel {}: policy {} is not in the closed family",
			Channel.ChannelID, Channel.Policy
		));
	}

	if ChannelFilter::Enum::From_Str(&Channel.Filter).is_none() {
		return Err(format!(
			"channel {}: filter {} is not in the closed family",
			Channel.ChannelID, Channel.Filter
		));
	}

	if ChannelSubscriber::Enum::From_Str(&Channel.Subscriber).is_none() {
		return Err(format!(
			"channel {}: subscriber {} is not in the closed family",
			Channel.ChannelID, Channel.Subscriber
		));
	}

	if ChannelCodec::Enum::From_Str(&Channel.Codec).is_none() {
		return Err(format!(
			"channel {}: codec {} is not in the closed family",
			Channel.ChannelID, Channel.Codec
		));
	}

	if ChannelTable::Enum::From_Str(&Channel.Table).is_none() {
		return Err(format!(
			"channel {}: table {} is not in the closed family",
			Channel.ChannelID, Channel.Table
		));
	}

	if ChannelKindEnum::From_Str(Channel.ChannelKind.As_Str()).is_none() {
		return Err(format!(
			"channel {}: kind {} is not in the closed core ChannelKind family",
			Channel.ChannelID,
			Channel.ChannelKind.As_Str()
		));
	}

	Ok(())
}

/// Proves every closed Channel family and core ChannelKind round-trips.
pub fn Families() -> Result<(), String> {
	for (Name, Count, Unique) in [
		(
			"ChannelKind",
			ChannelKindEnum::ALL.len(),
			Unique_Count(
				ChannelKindEnum::ALL.iter().map(|Each| Each.As_Str()).collect(),
			),
		),
		(
			"ChannelDirection",
			ChannelDirection::Enum::ALL.len(),
			Unique_Count(
				ChannelDirection::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelScope",
			ChannelScope::Enum::ALL.len(),
			Unique_Count(
				ChannelScope::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelRetention",
			ChannelRetention::Enum::ALL.len(),
			Unique_Count(
				ChannelRetention::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelBackpressure",
			ChannelBackpressure::Enum::ALL.len(),
			Unique_Count(
				ChannelBackpressure::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelAck",
			ChannelAck::Enum::ALL.len(),
			Unique_Count(
				ChannelAck::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelDispatch",
			ChannelDispatch::Enum::ALL.len(),
			Unique_Count(
				ChannelDispatch::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelPolicy",
			ChannelPolicy::Enum::ALL.len(),
			Unique_Count(
				ChannelPolicy::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelFilter",
			ChannelFilter::Enum::ALL.len(),
			Unique_Count(
				ChannelFilter::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelSubscriber",
			ChannelSubscriber::Enum::ALL.len(),
			Unique_Count(
				ChannelSubscriber::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelCodec",
			ChannelCodec::Enum::ALL.len(),
			Unique_Count(
				ChannelCodec::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
		(
			"ChannelTable",
			ChannelTable::Enum::ALL.len(),
			Unique_Count(
				ChannelTable::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			),
		),
	] {
		if Count != Unique {
			return Err(format!(
				"channel family {Name} has duplicate labels: {Count} values, {Unique} unique"
			));
		}
	}

	for Kind in ChannelKindEnum::ALL {
		if ChannelKindEnum::From_Str(Kind.As_Str()) != Some(*Kind) {
			return Err(format!(
				"channel kind {} does not round-trip",
				Kind.As_Str()
			));
		}

		if !crate::Surface::Kind::Enum::ALL.contains(&Surface_Kind(*Kind)) {
			return Err(format!(
				"channel kind {} maps outside SurfaceKind",
				Kind.As_Str()
			));
		}

		if !crate::Surface::Pattern::Enum::ALL.contains(&Pattern(*Kind)) {
			return Err(format!(
				"channel kind {} maps outside Pattern",
				Kind.As_Str()
			));
		}
	}

	Ok(())
}

fn Unique_Count(Labels: Vec<&'static str>) -> usize {
	let mut Seen: Vec<&'static str> = Vec::new();

	for Label in Labels {
		if !Seen.contains(&Label) {
			Seen.push(Label);
		}
	}

	Seen.len()
}

fn Codec_Of(Codec: &str) -> ChannelCodec::Enum {
	if Codec.contains("CrossLanguage") {
		ChannelCodec::Enum::CrossLanguage
	} else if Codec.contains("Boundary") {
		ChannelCodec::Enum::HostedBoundary
	} else if Codec == "None" || Codec.is_empty() {
		ChannelCodec::Enum::Identity
	} else if Codec.contains("Disk") || Codec.contains("Persistence") {
		ChannelCodec::Enum::Disk
	} else {
		ChannelCodec::Enum::Wire
	}
}

fn Subscriber_Of(Owner: &str) -> ChannelSubscriber::Enum {
	match Owner {
		"StockRenderer" => ChannelSubscriber::Enum::Renderer,

		"Mountain" => ChannelSubscriber::Enum::Mountain,

		"Node" => ChannelSubscriber::Enum::Node,

		"External" => ChannelSubscriber::Enum::External,

		"Maintain" => ChannelSubscriber::Enum::Maintain,

		"Rest" => ChannelSubscriber::Enum::Rest,

		_ => ChannelSubscriber::Enum::Renderer,
	}
}

/// Canonical service transport supporting rows (core Notice owner):
/// NoticeChannelRoute/NoticeChannelDelivery +
/// Channel::Route_Of/Delivery_Of.
pub use crate::Notice::{NoticeChannelDelivery, NoticeChannelRoute};
