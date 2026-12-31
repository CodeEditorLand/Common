//! # Surface::Pattern: the closed pattern set and the generic typed contract
//!
//! `Enum` is the one closed pattern enum. `NoticeSupport::NoticePatternKind`
//! is a compatibility re-export of this enum (no second pattern taxonomy).

/// The closed pattern set shared by every typed surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Enum {
	/// One request with one correlated response.
	RequestResponse,

	/// Fire-and-forget notification.
	Notification,

	/// Host-to-client event.
	Event,

	/// Multi-item stream or channel.
	Stream,

	/// Provider registration and lifetime.
	ProviderRegistration,

	/// Per-object handle ownership.
	ObjectHandle,

	/// State snapshot read or update.
	StateSnapshot,

	/// User-visible effect with an effect ledger entry.
	Effect,

	/// Callback or listener registration.
	Callback,

	/// Command execution.
	Command,

	/// Webview message.
	WebviewMessage,

	/// External protocol message (LSP/DAP/gRPC/HTTP/WebSocket/git CLI).
	ExternalProtocol,

	/// Compile-time build derivation.
	Derivation,

	/// Stock local-only surface with no transport.
	LocalOnly,
}

impl Default for Enum {
	fn default() -> Self { Self::RequestResponse }
}

impl Enum {
	/// Every pattern in stable order.
	pub const ALL:&[Enum] = &[
		Enum::RequestResponse,
		Enum::Notification,
		Enum::Event,
		Enum::Stream,
		Enum::ProviderRegistration,
		Enum::ObjectHandle,
		Enum::StateSnapshot,
		Enum::Effect,
		Enum::Callback,
		Enum::Command,
		Enum::WebviewMessage,
		Enum::ExternalProtocol,
		Enum::Derivation,
		Enum::LocalOnly,
	];

	/// Canonical pattern label.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Enum::RequestResponse => "RequestResponse",
			Enum::Notification => "Notification",
			Enum::Event => "Event",
			Enum::Stream => "Stream",
			Enum::ProviderRegistration => "ProviderRegistration",
			Enum::ObjectHandle => "ObjectHandle",
			Enum::StateSnapshot => "StateSnapshot",
			Enum::Effect => "Effect",
			Enum::Callback => "Callback",
			Enum::Command => "Command",
			Enum::WebviewMessage => "WebviewMessage",
			Enum::ExternalProtocol => "ExternalProtocol",
			Enum::Derivation => "Derivation",
			Enum::LocalOnly => "LocalOnly",
		}
	}

	/// Parses the canonical pattern label.
	pub fn From_Str(Text:&str) -> Option<Self> {
		Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
	}

	/// Whether the pattern crosses a communication boundary.
	pub const fn Is_Communication(self) -> bool {
		!matches!(self, Enum::Derivation | Enum::LocalOnly)
	}

	/// Whether the pattern carries a transport.
	pub const fn Has_Transport(self) -> bool {
		self.Is_Communication()
	}
}

/// The one generic typed surface contract: every pattern specializes this trait.
pub trait SurfacePattern {
	/// Request or argument payload type.
	type Request;

	/// Response or result payload type.
	type Response;

	/// Event payload type.
	type Event;

	/// Stream item payload type.
	type StreamItem;

	/// Handle or object reference type.
	type Handle;

	/// Key or identity type.
	type Key;

	/// Stored value type.
	type Value;

	/// Argument list type.
	type Arguments;

	/// Operation result type.
	type Result;

	/// The closed pattern this marker implements.
	const Pattern:Enum;
}

/// The communication specialization of `SurfacePattern`.
pub trait CommunicationPattern:SurfacePattern {
	/// Transport carrier type used by `Bridge<P>`.
	type Transport;
}

/// Request/response pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RequestResponse;
impl SurfacePattern for RequestResponse {
	type Request = String;
	type Response = String;
	type Event = ();
	type StreamItem = ();
	type Handle = String;
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::RequestResponse;
}
impl CommunicationPattern for RequestResponse { type Transport = String; }

/// Notification pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Notification;
impl SurfacePattern for Notification {
	type Request = String;
	type Response = ();
	type Event = ();
	type StreamItem = ();
	type Handle = ();
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = ();
	const Pattern:Enum = Enum::Notification;
}
impl CommunicationPattern for Notification { type Transport = String; }

/// Event pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Event;
impl SurfacePattern for Event {
	type Request = ();
	type Response = ();
	type Event = String;
	type StreamItem = ();
	type Handle = ();
	type Key = String;
	type Value = String;
	type Arguments = ();
	type Result = ();
	const Pattern:Enum = Enum::Event;
}
impl CommunicationPattern for Event { type Transport = String; }

/// Stream pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stream;
impl SurfacePattern for Stream {
	type Request = String;
	type Response = ();
	type Event = ();
	type StreamItem = String;
	type Handle = String;
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = ();
	const Pattern:Enum = Enum::Stream;
}
impl CommunicationPattern for Stream { type Transport = String; }

/// Provider-registration pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProviderRegistration;
impl SurfacePattern for ProviderRegistration {
	type Request = String;
	type Response = String;
	type Event = ();
	type StreamItem = ();
	type Handle = String;
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::ProviderRegistration;
}
impl CommunicationPattern for ProviderRegistration { type Transport = String; }

/// Object-handle pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ObjectHandle;
impl SurfacePattern for ObjectHandle {
	type Request = String;
	type Response = String;
	type Event = ();
	type StreamItem = ();
	type Handle = String;
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::ObjectHandle;
}
impl CommunicationPattern for ObjectHandle { type Transport = String; }

/// State-snapshot pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StateSnapshot;
impl SurfacePattern for StateSnapshot {
	type Request = String;
	type Response = String;
	type Event = ();
	type StreamItem = ();
	type Handle = ();
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::StateSnapshot;
}
impl CommunicationPattern for StateSnapshot { type Transport = String; }

/// Effect pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Effect;
impl SurfacePattern for Effect {
	type Request = String;
	type Response = String;
	type Event = ();
	type StreamItem = ();
	type Handle = ();
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::Effect;
}
impl CommunicationPattern for Effect { type Transport = String; }

/// Callback pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Callback;
impl SurfacePattern for Callback {
	type Request = String;
	type Response = ();
	type Event = String;
	type StreamItem = ();
	type Handle = String;
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = ();
	const Pattern:Enum = Enum::Callback;
}
impl CommunicationPattern for Callback { type Transport = String; }

/// Command pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Command;
impl SurfacePattern for Command {
	type Request = String;
	type Response = String;
	type Event = ();
	type StreamItem = ();
	type Handle = ();
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::Command;
}
impl CommunicationPattern for Command { type Transport = String; }

/// Webview-message pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WebviewMessage;
impl SurfacePattern for WebviewMessage {
	type Request = String;
	type Response = ();
	type Event = String;
	type StreamItem = ();
	type Handle = String;
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = ();
	const Pattern:Enum = Enum::WebviewMessage;
}
impl CommunicationPattern for WebviewMessage { type Transport = String; }

/// External-protocol pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExternalProtocol;
impl SurfacePattern for ExternalProtocol {
	type Request = String;
	type Response = String;
	type Event = String;
	type StreamItem = String;
	type Handle = String;
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::ExternalProtocol;
}
impl CommunicationPattern for ExternalProtocol { type Transport = String; }

/// Compile-time derivation pattern marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Derivation;
impl SurfacePattern for Derivation {
	type Request = String;
	type Response = String;
	type Event = ();
	type StreamItem = ();
	type Handle = ();
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::Derivation;
}
impl CommunicationPattern for Derivation { type Transport = (); }

/// Stock local-only pattern marker (no transport).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LocalOnly;
impl SurfacePattern for LocalOnly {
	type Request = String;
	type Response = String;
	type Event = String;
	type StreamItem = String;
	type Handle = String;
	type Key = String;
	type Value = String;
	type Arguments = String;
	type Result = String;
	const Pattern:Enum = Enum::LocalOnly;
}