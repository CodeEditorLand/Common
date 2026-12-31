//! # SurfaceTaxonomy::Channel: Notice Channel supporting types and closed taxonomy
//!
//! ## Contract
//!
//! - Reuses the single core Notice Channel model: crate::Notice::{Channel,
//!   ChannelKind, ChannelId, ChannelKey, ChannelSubject, ChannelNotice,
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
//!   ChannelKind from surface kind/pattern/family, ChannelId from descriptor ID,
//!   Route from Shape/Member, Table=Descriptor, Dispatch/Policy/Filter/
//!   Subscriber/Direction/Scope/Correlation/Sequence/Retention/Backpressure/Ack/
//!   Reply/Wire/Codec/Event/Message from the closed families and descriptor
//!   labels; Rows_From_Descriptors projects a canonical row set.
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
	ChannelId,
	ChannelKey,
	ChannelNotice,
	ChannelSubject,
	NoticeChannel,
};

/// Closed core Notice channel kind enum (re-exported without colliding with the
/// core ChannelKind alias name).
pub use crate::Notice::ChannelKind::Enum as ChannelKindEnum;

/// Closed channel direction family (core Notice Channel.Direction label).

pub mod ChannelDirection {
	/// One direction.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { ClientToHost, HostToClient, Bidirectional, Local }
	impl Enum {
		/// Every direction.
		pub const ALL:&[Enum] = &[Enum::ClientToHost, Enum::HostToClient, Enum::Bidirectional, Enum::Local];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::ClientToHost => "ClientToHost", Enum::HostToClient => "HostToClient", Enum::Bidirectional => "Bidirectional", Enum::Local => "Local" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::ClientToHost } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel scope family (core Notice Channel.Scope label).

pub mod ChannelScope {
	/// One scope.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Session, Window, Global, Stateless, Process, Profile }
	impl Enum {
		/// Every scope.
		pub const ALL:&[Enum] = &[Enum::Session, Enum::Window, Enum::Global, Enum::Stateless, Enum::Process, Enum::Profile];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::Session => "Session", Enum::Window => "Window", Enum::Global => "Global", Enum::Stateless => "Stateless", Enum::Process => "Process", Enum::Profile => "Profile" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::Session } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel retention family.

pub mod ChannelRetention {
	/// One retention policy.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Ephemeral, Session, Durable, Persistent }
	impl Enum {
		/// Every retention policy.
		pub const ALL:&[Enum] = &[Enum::Ephemeral, Enum::Session, Enum::Durable, Enum::Persistent];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::Ephemeral => "Ephemeral", Enum::Session => "Session", Enum::Durable => "Durable", Enum::Persistent => "Persistent" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::Session } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel backpressure family.

pub mod ChannelBackpressure {
	/// One backpressure policy.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Block, Drop, Buffer, Latest, Reject }
	impl Enum {
		/// Every backpressure policy.
		pub const ALL:&[Enum] = &[Enum::Block, Enum::Drop, Enum::Buffer, Enum::Latest, Enum::Reject];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::Block => "Block", Enum::Drop => "Drop", Enum::Buffer => "Buffer", Enum::Latest => "Latest", Enum::Reject => "Reject" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::Buffer } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel acknowledgement family.

pub mod ChannelAck {
	/// One acknowledgement policy.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { None, Reply, Ack, Receipt, Idempotent }
	impl Enum {
		/// Every acknowledgement policy.
		pub const ALL:&[Enum] = &[Enum::None, Enum::Reply, Enum::Ack, Enum::Receipt, Enum::Idempotent];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::None => "None", Enum::Reply => "Reply", Enum::Ack => "Ack", Enum::Receipt => "Receipt", Enum::Idempotent => "Idempotent" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::None } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel dispatch family.

pub mod ChannelDispatch {
	/// One dispatch mode.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Direct, Router, Broadcast, PubSub, Queue, Fanout }
	impl Enum {
		/// Every dispatch mode.
		pub const ALL:&[Enum] = &[Enum::Direct, Enum::Router, Enum::Broadcast, Enum::PubSub, Enum::Queue, Enum::Fanout];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::Direct => "Direct", Enum::Router => "Router", Enum::Broadcast => "Broadcast", Enum::PubSub => "PubSub", Enum::Queue => "Queue", Enum::Fanout => "Fanout" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::Router } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel policy family.

pub mod ChannelPolicy {
	/// One channel policy.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Owned, Borrowed, Bounded, AppendOnly, Versioned, Disabled }
	impl Enum {
		/// Every channel policy.
		pub const ALL:&[Enum] = &[Enum::Owned, Enum::Borrowed, Enum::Bounded, Enum::AppendOnly, Enum::Versioned, Enum::Disabled];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::Owned => "Owned", Enum::Borrowed => "Borrowed", Enum::Bounded => "Bounded", Enum::AppendOnly => "AppendOnly", Enum::Versioned => "Versioned", Enum::Disabled => "Disabled" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::Owned } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel filter family.

pub mod ChannelFilter {
	/// One channel filter.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { None, Origin, Capability, Owner, Pattern, Route }
	impl Enum {
		/// Every channel filter.
		pub const ALL:&[Enum] = &[Enum::None, Enum::Origin, Enum::Capability, Enum::Owner, Enum::Pattern, Enum::Route];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::None => "None", Enum::Origin => "Origin", Enum::Capability => "Capability", Enum::Owner => "Owner", Enum::Pattern => "Pattern", Enum::Route => "Route" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::None } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel subscriber family.

pub mod ChannelSubscriber {
	/// One subscriber plane.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Renderer, Mountain, Node, External, Maintain, Rest, ExtensionHost, Webview }
	impl Enum {
		/// Every subscriber plane.
		pub const ALL:&[Enum] = &[Enum::Renderer, Enum::Mountain, Enum::Node, Enum::External, Enum::Maintain, Enum::Rest, Enum::ExtensionHost, Enum::Webview];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::Renderer => "Renderer", Enum::Mountain => "Mountain", Enum::Node => "Node", Enum::External => "External", Enum::Maintain => "Maintain", Enum::Rest => "Rest", Enum::ExtensionHost => "ExtensionHost", Enum::Webview => "Webview" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::Renderer } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel codec family.

pub mod ChannelCodec {
	/// One channel codec.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Identity, HostedBoundary, CrossLanguage, Compressed, Wire, Disk }
	impl Enum {
		/// Every channel codec.
		pub const ALL:&[Enum] = &[Enum::Identity, Enum::HostedBoundary, Enum::CrossLanguage, Enum::Compressed, Enum::Wire, Enum::Disk];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::Identity => "Identity", Enum::HostedBoundary => "HostedBoundary", Enum::CrossLanguage => "CrossLanguage", Enum::Compressed => "Compressed", Enum::Wire => "Wire", Enum::Disk => "Disk" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::HostedBoundary } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Closed channel table family.

pub mod ChannelTable {
	/// One channel table.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Descriptor, Derived, Upstream, InMemory }
	impl Enum {
		/// Every channel table.
		pub const ALL:&[Enum] = &[Enum::Descriptor, Enum::Derived, Enum::Upstream, Enum::InMemory];
		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self { Enum::Descriptor => "Descriptor", Enum::Derived => "Derived", Enum::Upstream => "Upstream", Enum::InMemory => "InMemory" }
		}
		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
	impl Default for Enum { fn default() -> Self { Enum::Descriptor } }
	/// Parses the canonical label at the module level.
	pub fn From_Str(Text:&str) -> Option<Enum> { Enum::From_Str(Text) }
}

/// Default surface kind for one core Notice channel kind.
pub fn Surface_Kind(Kind:ChannelKindEnum) -> super::super::Surface::Kind::Enum {
	use super::super::Surface::Kind::Enum as KindEnum;

	match Kind {
		ChannelKindEnum::WindIpc | ChannelKindEnum::SkyEvent | ChannelKindEnum::Route | ChannelKindEnum::Endpoint | ChannelKindEnum::Topic | ChannelKindEnum::Channel => KindEnum::HostBoundaryIPC,
		ChannelKindEnum::MainThreadProtocol | ChannelKindEnum::ExtHostRpc | ChannelKindEnum::Event | ChannelKindEnum::Signal | ChannelKindEnum::Notification | ChannelKindEnum::RequestResponse => KindEnum::MainThreadProtocol,
		ChannelKindEnum::WebviewMessage | ChannelKindEnum::Stream => KindEnum::WorkbenchService,
		ChannelKindEnum::ExternalProtocol => KindEnum::ExternalProtocol,
		ChannelKindEnum::Command => KindEnum::Contribution,
		ChannelKindEnum::Local | ChannelKindEnum::InProcess | ChannelKindEnum::Callback => KindEnum::UserInterfaceLocalOnly,
	}
}

/// Default surface pattern for one core Notice channel kind.
pub fn Pattern(Kind:ChannelKindEnum) -> super::super::Surface::Pattern::Enum {
	use super::super::Surface::Pattern::Enum as PatternEnum;

	match Kind {
		ChannelKindEnum::WindIpc | ChannelKindEnum::ExtHostRpc | ChannelKindEnum::MainThreadProtocol | ChannelKindEnum::Endpoint | ChannelKindEnum::RequestResponse | ChannelKindEnum::Channel => PatternEnum::RequestResponse,
		ChannelKindEnum::SkyEvent | ChannelKindEnum::Event | ChannelKindEnum::Signal | ChannelKindEnum::Topic => PatternEnum::Event,
		ChannelKindEnum::WebviewMessage => PatternEnum::WebviewMessage,
		ChannelKindEnum::ExternalProtocol => PatternEnum::ExternalProtocol,
		ChannelKindEnum::Command | ChannelKindEnum::Route => PatternEnum::Command,
		ChannelKindEnum::Stream => PatternEnum::Stream,
		ChannelKindEnum::Local | ChannelKindEnum::InProcess => PatternEnum::LocalOnly,
		ChannelKindEnum::Callback => PatternEnum::Callback,
		ChannelKindEnum::Notification => PatternEnum::Notification,
	}
}

/// Default owning plane label for one core Notice channel kind.
pub fn Authority(Kind:ChannelKindEnum) -> &'static str {
	match Kind {
		ChannelKindEnum::WindIpc | ChannelKindEnum::SkyEvent | ChannelKindEnum::WebviewMessage | ChannelKindEnum::Route | ChannelKindEnum::Endpoint | ChannelKindEnum::Topic | ChannelKindEnum::Channel => "Mountain",
		ChannelKindEnum::MainThreadProtocol | ChannelKindEnum::ExtHostRpc | ChannelKindEnum::Event | ChannelKindEnum::Command | ChannelKindEnum::Signal | ChannelKindEnum::Notification | ChannelKindEnum::InProcess | ChannelKindEnum::Callback | ChannelKindEnum::RequestResponse => "StockRenderer",
		ChannelKindEnum::ExternalProtocol => "External",
		ChannelKindEnum::Stream => "Node",
		ChannelKindEnum::Local => "StockRenderer",
	}
}

/// Default direction for one core Notice channel kind.
pub fn Direction(Kind:ChannelKindEnum) -> ChannelDirection::Enum {
	use ChannelDirection::Enum as DirectionEnum;

	match Kind {
		ChannelKindEnum::Event | ChannelKindEnum::SkyEvent | ChannelKindEnum::Signal | ChannelKindEnum::Notification => DirectionEnum::HostToClient,
		ChannelKindEnum::InProcess | ChannelKindEnum::Callback | ChannelKindEnum::Local => DirectionEnum::Local,
		ChannelKindEnum::Stream | ChannelKindEnum::WebviewMessage | ChannelKindEnum::ExternalProtocol | ChannelKindEnum::Topic => DirectionEnum::Bidirectional,
		_ => DirectionEnum::ClientToHost,
	}
}

/// Default scope for one core Notice channel kind.
pub fn Scope(Kind:ChannelKindEnum) -> ChannelScope::Enum {
	use ChannelScope::Enum as ScopeEnum;

	match Kind {
		ChannelKindEnum::WindIpc | ChannelKindEnum::SkyEvent | ChannelKindEnum::Route | ChannelKindEnum::Endpoint | ChannelKindEnum::Topic | ChannelKindEnum::Command | ChannelKindEnum::Channel => ScopeEnum::Window,
		ChannelKindEnum::InProcess | ChannelKindEnum::Signal | ChannelKindEnum::Local => ScopeEnum::Stateless,
		ChannelKindEnum::ExternalProtocol => ScopeEnum::Process,
		_ => ScopeEnum::Session,
	}
}

/// Default retention for one core Notice channel kind.
pub fn Retention(Kind:ChannelKindEnum) -> ChannelRetention::Enum {
	use ChannelRetention::Enum as RetentionEnum;

	match Kind {
		ChannelKindEnum::Stream | ChannelKindEnum::Topic => RetentionEnum::Session,
		ChannelKindEnum::Command | ChannelKindEnum::Event => RetentionEnum::Durable,
		ChannelKindEnum::InProcess | ChannelKindEnum::Signal | ChannelKindEnum::Callback | ChannelKindEnum::Local => RetentionEnum::Ephemeral,
		_ => RetentionEnum::Session,
	}
}

/// Default backpressure policy for one core Notice channel kind.
pub fn Backpressure(Kind:ChannelKindEnum) -> ChannelBackpressure::Enum {
	use ChannelBackpressure::Enum as BackpressureEnum;

	match Kind {
		ChannelKindEnum::Stream | ChannelKindEnum::Topic => BackpressureEnum::Latest,
		ChannelKindEnum::Event | ChannelKindEnum::SkyEvent | ChannelKindEnum::Signal => BackpressureEnum::Drop,
		ChannelKindEnum::Command | ChannelKindEnum::WindIpc | ChannelKindEnum::ExternalProtocol => BackpressureEnum::Reject,
		_ => BackpressureEnum::Buffer,
	}
}

/// Default acknowledgement policy for one core Notice channel kind.
pub fn Ack(Kind:ChannelKindEnum) -> ChannelAck::Enum {
	use ChannelAck::Enum as AckEnum;

	match Kind {
		ChannelKindEnum::WindIpc | ChannelKindEnum::ExternalProtocol | ChannelKindEnum::MainThreadProtocol | ChannelKindEnum::ExtHostRpc | ChannelKindEnum::Endpoint | ChannelKindEnum::RequestResponse => AckEnum::Reply,
		ChannelKindEnum::Command => AckEnum::Receipt,
		ChannelKindEnum::Stream | ChannelKindEnum::Topic => AckEnum::Idempotent,
		ChannelKindEnum::Event | ChannelKindEnum::SkyEvent | ChannelKindEnum::Signal | ChannelKindEnum::Notification | ChannelKindEnum::InProcess | ChannelKindEnum::Callback | ChannelKindEnum::Local => AckEnum::None,
		ChannelKindEnum::WebviewMessage | ChannelKindEnum::Route | ChannelKindEnum::Channel => AckEnum::Ack,
	}
}

/// Default dispatch mode for one core Notice channel kind.
pub fn Dispatch(Kind:ChannelKindEnum) -> ChannelDispatch::Enum {
	use ChannelDispatch::Enum as DispatchEnum;

	match Kind {
		ChannelKindEnum::SkyEvent | ChannelKindEnum::Event | ChannelKindEnum::Signal | ChannelKindEnum::Topic => DispatchEnum::PubSub,
		ChannelKindEnum::Notification => DispatchEnum::Broadcast,
		ChannelKindEnum::Stream => DispatchEnum::Queue,
		ChannelKindEnum::Command | ChannelKindEnum::Route | ChannelKindEnum::Endpoint | ChannelKindEnum::Channel => DispatchEnum::Router,
		ChannelKindEnum::InProcess | ChannelKindEnum::Callback | ChannelKindEnum::Local => DispatchEnum::Direct,
		_ => DispatchEnum::Router,
	}
}

/// Classifies a canonical descriptor row into a core Notice channel kind.
pub fn Classify(Row:&super::super::Surface::Descriptor::Struct) -> ChannelKindEnum {
	use super::super::Surface::Kind::Enum as Kind;
	use super::super::Surface::Pattern::Enum as PatternEnum;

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

	if Row.Family == "MainThreadProtocol" || Row.Kind == Kind::MainThreadProtocol {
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

	if Row.Kind == Kind::Provider || Row.Kind == Kind::ObjectHandle || Row.Kind == Kind::State {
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
		PatternEnum::LocalOnly | PatternEnum::Derivation => ChannelKindEnum::InProcess,
		PatternEnum::RequestResponse => match Row.Kind {
			Kind::ExtensionAPI => ChannelKindEnum::ExtHostRpc,
			_ => ChannelKindEnum::Endpoint,
		},
		PatternEnum::ProviderRegistration | PatternEnum::ObjectHandle | PatternEnum::StateSnapshot | PatternEnum::Effect => ChannelKindEnum::Route,
	}
}

/// Derives one core Notice Channel from a canonical SurfaceDescriptor row.
pub fn From_Descriptor_Row(Row:&super::super::Surface::Descriptor::Struct) -> Channel {
	let Kind = Classify(Row);

	let Owner = match Row.Owner.trim().is_empty() {
		true => Authority(Kind).to_string(),

		false => Row.Owner.clone(),
	};

	let Direction_Label = match ChannelDirection::From_Str(&Row.Direction) {
		Some(Value) => Value,

		None => Direction(Kind),
	};

	let Scope_Label = match ChannelScope::From_Str(&Row.SessionScope) {
		Some(Value) => Value,

		None => Scope(Kind),
	};

	let Codec_Label = Codec_Of(&Row.Codec);

	Channel {
		ChannelKind:Kind,
		ChannelId:Row.ID.clone(),
		Route:format!("{}/{}", Row.Shape, Row.Member),
		Table:ChannelTable::Enum::Descriptor.As_Str().to_string(),
		Dispatch:Dispatch(Kind).As_Str().to_string(),
		Policy:ChannelPolicy::Enum::Owned.As_Str().to_string(),
		Filter:ChannelFilter::Enum::None.As_Str().to_string(),
		Subscriber:Subscriber_Of(&Owner).As_Str().to_string(),
		Direction:Direction_Label.As_Str().to_string(),
		Scope:Scope_Label.As_Str().to_string(),
		Correlation:Row.Provenance.clone(),
		Sequence:0,
		Retention:Retention(Kind).As_Str().to_string(),
		Backpressure:Backpressure(Kind).As_Str().to_string(),
		Ack:Ack(Kind).As_Str().to_string(),
		Reply:Row.ReplyPolicy.clone(),
		Wire:Row.Codec.clone(),
		Codec:Codec_Label.As_Str().to_string(),
		Event:Row.Event.clone(),
		Message:Row.TypeSignature.clone(),
		Priority:String::new(),
		Ordering:String::new(),
		Compression:String::new(),
		Transport_Hint:String::new(),
	}
}

/// Projects a canonical descriptor row set into core Notice Channel rows.
pub fn Rows_From_Descriptors(Rows:&[super::super::Surface::Descriptor::Struct]) -> Vec<Channel> {
	Rows.iter().map(From_Descriptor_Row).collect()
}

/// Validates one Notice Channel row against the closed families.
pub fn Validate(Channel:&Channel) -> Result<(), String> {
	if Channel.ChannelId.trim().is_empty() {
		return Err(String::from("channel: ChannelId must not be empty"));
	}

	if Channel.Route.trim().is_empty() {
		return Err(format!("channel {}: Route must not be empty", Channel.ChannelId));
	}

	if ChannelDirection::From_Str(&Channel.Direction).is_none() {
		return Err(format!("channel {}: direction {} is not in the closed family", Channel.ChannelId, Channel.Direction));
	}

	if ChannelScope::From_Str(&Channel.Scope).is_none() {
		return Err(format!("channel {}: scope {} is not in the closed family", Channel.ChannelId, Channel.Scope));
	}

	if ChannelRetention::From_Str(&Channel.Retention).is_none() {
		return Err(format!("channel {}: retention {} is not in the closed family", Channel.ChannelId, Channel.Retention));
	}

	if ChannelBackpressure::From_Str(&Channel.Backpressure).is_none() {
		return Err(format!("channel {}: backpressure {} is not in the closed family", Channel.ChannelId, Channel.Backpressure));
	}

	if ChannelAck::From_Str(&Channel.Ack).is_none() {
		return Err(format!("channel {}: ack {} is not in the closed family", Channel.ChannelId, Channel.Ack));
	}

	if ChannelDispatch::From_Str(&Channel.Dispatch).is_none() {
		return Err(format!("channel {}: dispatch {} is not in the closed family", Channel.ChannelId, Channel.Dispatch));
	}

	if ChannelPolicy::From_Str(&Channel.Policy).is_none() {
		return Err(format!("channel {}: policy {} is not in the closed family", Channel.ChannelId, Channel.Policy));
	}

	if ChannelFilter::From_Str(&Channel.Filter).is_none() {
		return Err(format!("channel {}: filter {} is not in the closed family", Channel.ChannelId, Channel.Filter));
	}

	if ChannelSubscriber::From_Str(&Channel.Subscriber).is_none() {
		return Err(format!("channel {}: subscriber {} is not in the closed family", Channel.ChannelId, Channel.Subscriber));
	}

	if ChannelCodec::From_Str(&Channel.Codec).is_none() {
		return Err(format!("channel {}: codec {} is not in the closed family", Channel.ChannelId, Channel.Codec));
	}

	if ChannelTable::From_Str(&Channel.Table).is_none() {
		return Err(format!("channel {}: table {} is not in the closed family", Channel.ChannelId, Channel.Table));
	}

	if ChannelKindEnum::From_Str(Channel.ChannelKind.As_Str()).is_none() {
		return Err(format!("channel {}: kind {} is not in the closed core ChannelKind family", Channel.ChannelId, Channel.ChannelKind.As_Str()));
	}

	Ok(())
}

/// Proves every closed Channel family and core ChannelKind round-trips.
pub fn Families() -> Result<(), String> {
	for (Name, Count, Unique) in [
		("ChannelKind", ChannelKindEnum::ALL.len(), Unique_Count(ChannelKindEnum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelDirection", ChannelDirection::Enum::ALL.len(), Unique_Count(ChannelDirection::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelScope", ChannelScope::Enum::ALL.len(), Unique_Count(ChannelScope::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelRetention", ChannelRetention::Enum::ALL.len(), Unique_Count(ChannelRetention::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelBackpressure", ChannelBackpressure::Enum::ALL.len(), Unique_Count(ChannelBackpressure::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelAck", ChannelAck::Enum::ALL.len(), Unique_Count(ChannelAck::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelDispatch", ChannelDispatch::Enum::ALL.len(), Unique_Count(ChannelDispatch::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelPolicy", ChannelPolicy::Enum::ALL.len(), Unique_Count(ChannelPolicy::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelFilter", ChannelFilter::Enum::ALL.len(), Unique_Count(ChannelFilter::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelSubscriber", ChannelSubscriber::Enum::ALL.len(), Unique_Count(ChannelSubscriber::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelCodec", ChannelCodec::Enum::ALL.len(), Unique_Count(ChannelCodec::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
		("ChannelTable", ChannelTable::Enum::ALL.len(), Unique_Count(ChannelTable::Enum::ALL.iter().map(|Each| Each.As_Str()).collect())),
	] {
		if Count != Unique {
			return Err(format!("channel family {Name} has duplicate labels: {Count} values, {Unique} unique"));
		}
	}

	for Kind in ChannelKindEnum::ALL {
		if ChannelKindEnum::From_Str(Kind.As_Str()) != Some(*Kind) {
			return Err(format!("channel kind {} does not round-trip", Kind.As_Str()));
		}

		if !super::super::Surface::Kind::Enum::ALL.contains(&Surface_Kind(*Kind)) {
			return Err(format!("channel kind {} maps outside SurfaceKind", Kind.As_Str()));
		}

		if !super::super::Surface::Pattern::Enum::ALL.contains(&Pattern(*Kind)) {
			return Err(format!("channel kind {} maps outside Pattern", Kind.As_Str()));
		}
	}

	Ok(())
}

fn Unique_Count(Labels:Vec<&'static str>) -> usize {
	let mut Seen:Vec<&'static str> = Vec::new();

	for Label in Labels {
		if !Seen.contains(&Label) {
			Seen.push(Label);
		}
	}

	Seen.len()
}

fn Codec_Of(Codec:&str) -> ChannelCodec::Enum {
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

fn Subscriber_Of(Owner:&str) -> ChannelSubscriber::Enum {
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

/// Canonical Notice generic join aliases: Link<R>/Edge<R> = Notice<RelationKind<R>>.
pub use crate::Notice::{Edge as NoticeEdge, Link as NoticeLink};

/// Canonical service transport supporting rows (core Notice owner):
/// NoticeChannelRoute/NoticeChannelDelivery + Channel::Route_Of/Delivery_Of.
pub use crate::Notice::{NoticeChannelDelivery, NoticeChannelRoute};