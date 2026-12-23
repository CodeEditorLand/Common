//! # Transport::Manifest::Entry: the typed manifest rows
//!
//! ## Contract
//!
//! - `Entry` is one manifest row: `ID`, `Kind`, `Direction`, primary `Wire`,
//!   `Shape`, optional `Proxy`, required `Handler`, optional `EffectClaim`,
//!   optional `ChannelId`, `Cancellation`, `Priority`, `Owner` and the
//!   `Transports` that can carry it.
//! - `Channel` is one transport channel row: `ID`, `Wire`, `NumericId`, `Kind`,
//!   `Methods`, `Events`, optional `Proxy`/`Handler`, `Cancellation`,
//!   `Backpressure` and `Reconnect`.
//! - `Wire` names the concrete carrier: `GrpcNative`, `GrpcWeb`, `TauriIPC`,
//!   `TauriChannel`, `TauriEvents`, `WebSocket`, `ElectronIPC` or `None`.
//!   `Wire::Type() -> Transport::Type::Enum` maps it onto the existing
//!   transport-family enum (`gRPC`, `IPC`, `WASM`, `Unknown`) so no second
//!   family enum exists.
//! - `Priority` is the existing `IPC::Channel::Priority::Enum`, serialized as
//!   `High`/`Normal`/`Low` by `PrioritySerde`; `PriorityName` and
//!   `PriorityFromName` expose the same spelling.
//! - `Plane` names the owning product plane as a typed view of
//!   `Store::Vocabulary::Plane`; `Plane::AsStr` and `FromStr` read the Store
//!   vocabulary constants so the spellings cannot drift.
//! - `ShapeSource` names where a shape is owned: `Rest`, `Water`, `Common`,
//!   `Proto` or `None`; `ShapeRef::None()` builds the empty shape.
//! - `MUST` round-trip every row through serde with the declared spellings
//!   (mechanism: derives plus `PrioritySerde`).
//!
//! ## Limits
//!
//! - `Wire::Type()` maps `WebSocket` and `None` to `Transport::Type::Enum::
//!   Unknown`: the existing family enum has no WebSocket family and this module
//!   does not widen it.
//! - The reference structs (`ProxyRef`, `HandlerRef`, `EffectClaimRef`) are
//!   keys into their owning tables, not copies of `Store::Proxy::Type`,
//!   `HandlerRegistry` rows or `Rest::Fact::EffectClaims::Row::Struct`.
//! - The row types are plain declarations: `Validate` owns consistency checks
//!   and `Lookup` owns resolution; nothing here dispatches or encodes.

use std::{fmt, str::FromStr};

use anyhow::anyhow;
use serde::{Deserialize, Serialize};

use crate::{IPC::Channel::Priority, Transport::Type as TransportType};

/// What a manifest row describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
	/// A client-to-host request expecting one response.
	Request,

	/// A client-to-host fire-and-forget notification.
	Notification,

	/// A host-to-client event.
	Event,

	/// A method call on a transport channel.
	ChannelCall,

	/// An event delivered on a transport channel.
	ChannelEvent,
}

/// Which way a manifest row flows between client and host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Direction {
	/// Client/renderer to host/Mountain.
	ClientToHost,

	/// Host/Mountain to client/renderer.
	HostToClient,

	/// Either direction on one channel.
	Bidirectional,
}

/// The concrete carrier a manifest row can use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Wire {
	/// Native gRPC over HTTP/2 (Node, Server, Cocoon, Worker).
	GrpcNative,

	/// gRPC-Web/Connect over HTTP (browser, Tauri WebView).
	GrpcWeb,

	/// Tauri IPC command invocation.
	TauriIPC,

	/// Tauri binary channel framing.
	TauriChannel,

	/// Tauri event bridge (`sky://` events).
	TauriEvents,

	/// WebSocket transport.
	WebSocket,

	/// Electron IPC.
	ElectronIPC,

	/// No carrier; the row is declaration-only.
	None,
}

impl Wire {
	/// The wire's declared spelling.
	pub fn AsStr(&self) -> &'static str {
		match self {
			Self::GrpcNative => "GrpcNative",

			Self::GrpcWeb => "GrpcWeb",

			Self::TauriIPC => "TauriIPC",

			Self::TauriChannel => "TauriChannel",

			Self::TauriEvents => "TauriEvents",

			Self::WebSocket => "WebSocket",

			Self::ElectronIPC => "ElectronIPC",

			Self::None => "None",
		}
	}

	/// The existing transport family this wire belongs to.
	pub fn Type(&self) -> TransportType::Enum {
		match self {
			Self::GrpcNative | Self::GrpcWeb => TransportType::Enum::gRPC,

			Self::TauriIPC
			| Self::TauriChannel
			| Self::TauriEvents
			| Self::ElectronIPC => TransportType::Enum::IPC,

			Self::WebSocket | Self::None => TransportType::Enum::Unknown,
		}
	}

	/// Whether this is a gRPC wire (`GrpcNative` or `GrpcWeb`).
	pub fn IsGrpc(&self) -> bool {
		matches!(self, Self::GrpcNative | Self::GrpcWeb)
	}

	/// Whether this is a Tauri wire (`TauriIPC`, `TauriChannel` or
	/// `TauriEvents`).
	pub fn IsTauri(&self) -> bool {
		matches!(self, Self::TauriIPC | Self::TauriChannel | Self::TauriEvents)
	}

	/// Whether a concrete carrier is named (not `None`).
	pub fn IsConcrete(&self) -> bool { !matches!(self, Self::None) }
}

impl fmt::Display for Wire {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsStr())
	}
}

impl FromStr for Wire {
	type Err = anyhow::Error;

	fn from_str(Input:&str) -> Result<Self, Self::Err> {
		match Input {
			"GrpcNative" => Ok(Self::GrpcNative),

			"GrpcWeb" => Ok(Self::GrpcWeb),

			"TauriIPC" => Ok(Self::TauriIPC),

			"TauriChannel" => Ok(Self::TauriChannel),

			"TauriEvents" => Ok(Self::TauriEvents),

			"WebSocket" => Ok(Self::WebSocket),

			"ElectronIPC" => Ok(Self::ElectronIPC),

			"None" => Ok(Self::None),

			_ => Err(anyhow!("Unknown transport wire: {}", Input)),
		}
	}
}

/// The product plane that owns a manifest row: a typed view of
/// `Store::Vocabulary::Plane`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Plane {
	/// The renderer main process (`Store::Vocabulary::Plane::Renderer_Main`).
	RendererMain,

	/// The renderer extension host (`Renderer_Ext_Host`).
	RendererExtHost,

	/// The extension host main process (`Ext_Host_Main`).
	ExtHostMain,

	/// The shared process (`Shared_Process`).
	SharedProcess,

	/// The Sky bridge (`Sky_Bridge`).
	SkyBridge,

	/// The Tauri host (`Tauri`).
	Tauri,

	/// An extension contribution (`Contribution`).
	Contribution,

	/// A service declaration (`Service`).
	Service,

	/// A host port (`Host`).
	Host,

	/// A placed artefact (`Artifact`).
	Artifact,

	/// A proxy interface method surface (`Proxy`).
	Proxy,

	/// A route surface (`Route`).
	Route,

	/// A service boundary surface (`Boundary`).
	Boundary,
}

impl Plane {
	/// The plane's declared spelling, read from `Store::Vocabulary::Plane`.
	pub fn AsStr(&self) -> &'static str {
		use Store::Vocabulary::Plane as Vocabulary;

		match self {
			Self::RendererMain => Vocabulary::Renderer_Main,

			Self::RendererExtHost => Vocabulary::Renderer_Ext_Host,

			Self::ExtHostMain => Vocabulary::Ext_Host_Main,

			Self::SharedProcess => Vocabulary::Shared_Process,

			Self::SkyBridge => Vocabulary::Sky_Bridge,

			Self::Tauri => Vocabulary::Tauri,

			Self::Contribution => Vocabulary::Contribution,

			Self::Service => Vocabulary::Service,

			Self::Host => Vocabulary::Host,

			Self::Artifact => Vocabulary::Artifact,

			Self::Proxy => Vocabulary::Proxy,

			Self::Route => Vocabulary::Route,

			Self::Boundary => Vocabulary::Boundary,
		}
	}
}

impl fmt::Display for Plane {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsStr())
	}
}

impl FromStr for Plane {
	type Err = anyhow::Error;

	fn from_str(Input:&str) -> Result<Self, Self::Err> {
		use Store::Vocabulary::Plane as Vocabulary;

		match Input {
			Vocabulary::Renderer_Main => Ok(Self::RendererMain),

			Vocabulary::Renderer_Ext_Host => Ok(Self::RendererExtHost),

			Vocabulary::Ext_Host_Main => Ok(Self::ExtHostMain),

			Vocabulary::Shared_Process => Ok(Self::SharedProcess),

			Vocabulary::Sky_Bridge => Ok(Self::SkyBridge),

			Vocabulary::Tauri => Ok(Self::Tauri),

			Vocabulary::Contribution => Ok(Self::Contribution),

			Vocabulary::Service => Ok(Self::Service),

			Vocabulary::Host => Ok(Self::Host),

			Vocabulary::Artifact => Ok(Self::Artifact),

			Vocabulary::Proxy => Ok(Self::Proxy),

			Vocabulary::Route => Ok(Self::Route),

			Vocabulary::Boundary => Ok(Self::Boundary),

			_ => Err(anyhow!("Unknown transport manifest plane: {}", Input)),
		}
	}
}

/// Where a shape reference is owned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShapeSource {
	/// A Rest schema fact.
	Rest,

	/// A Water summary/MainContext shape.
	Water,

	/// A Common DTO or contract type.
	Common,

	/// A Vine protocol message.
	Proto,

	/// No shape is attached to the row.
	None,
}

/// A reference to the payload shape of a manifest row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeRef {
	/// The shape name (e.g. a method or message name).
	pub Name:String,

	/// The owning schema id, or empty when the source carries no schema id.
	pub SchemaId:String,

	/// Which owner the shape comes from.
	pub Source:ShapeSource,
}

impl Default for ShapeRef {
	fn default() -> Self { Self::None() }
}

impl ShapeRef {
	/// The empty shape: `Source = None`, empty name and schema id.
	pub fn None() -> Self {
		Self {
			Name:String::new(),

			SchemaId:String::new(),

			Source:ShapeSource::None,
		}
	}

	/// A named shape owned by `Source`.
	pub fn New(
		Name:impl Into<String>,

		SchemaId:impl Into<String>,

		Source:ShapeSource,
	) -> Self {
		Self { Name:Name.into(), SchemaId:SchemaId.into(), Source }
	}
}

/// A reference to one extension-host RPC proxy (`Store::Proxy::Type` key).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxyRef {
	/// The proxy name (`createProxyIdentifier('MainThreadX')`).
	pub ID:String,

	/// The shape interface named in the proxy declaration, or empty.
	pub Interface:String,
}

impl ProxyRef {
	/// A proxy reference with the given id and interface.
	pub fn New(ID:impl Into<String>, Interface:impl Into<String>) -> Self {
		Self { ID:ID.into(), Interface:Interface.into() }
	}
}

/// A reference to one handler row (`HandlerRegistry` key).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandlerRef {
	/// The wire name the handler is registered under.
	pub Wire:String,

	/// The handler module path (e.g. `Configuration::Get`).
	pub Module:String,

	/// The handler function name (`Route` or `Fn`).
	pub Function:String,
}

impl HandlerRef {
	/// A handler reference with the given wire, module and function.
	pub fn New(
		Wire:impl Into<String>,

		Module:impl Into<String>,

		Function:impl Into<String>,
	) -> Self {
		Self {
			Wire:Wire.into(),

			Module:Module.into(),

			Function:Function.into(),
		}
	}
}

/// A reference to one effect claim (`Rest::Fact::EffectClaims::Row::Struct`
/// key).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectClaimRef {
	/// The claim domain module name (e.g. `Configuration`).
	pub Domain:String,

	/// The claimed method or pattern.
	pub Method:String,
}

impl EffectClaimRef {
	/// An effect-claim reference with the given domain and method.
	pub fn New(Domain:impl Into<String>, Method:impl Into<String>) -> Self {
		Self { Domain:Domain.into(), Method:Method.into() }
	}
}

/// A channel identifier: the channel name a `Channel` row is keyed by.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChannelId(pub String);

impl ChannelId {
	/// A channel id with the given name.
	pub fn New(ID:impl Into<String>) -> Self { Self(ID.into()) }

	/// The channel name.
	pub fn AsStr(&self) -> &str { &self.0 }
}

impl fmt::Display for ChannelId {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsStr())
	}
}

impl From<String> for ChannelId {
	fn from(ID:String) -> Self { Self(ID) }
}

impl From<&str> for ChannelId {
	fn from(ID:&str) -> Self { Self(ID.to_string()) }
}

/// Whether a row can be cancelled, and the method that cancels it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cancellation {
	/// Whether cancellation is supported.
	pub Supported:bool,

	/// The cancel method/wire, empty when unsupported.
	pub Method:String,
}

impl Default for Cancellation {
	fn default() -> Self { Self { Supported:false, Method:String::new() } }
}

impl Cancellation {
	/// No cancellation.
	pub fn None() -> Self { Self::default() }

	/// Cancellation through `Method`.
	pub fn Operation(Method:impl Into<String>) -> Self {
		Self { Supported:true, Method:Method.into() }
	}
}

/// How a channel handles a slow consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackpressureMode {
	/// No buffering; the producer waits or refuses.
	None,

	/// Buffer up to `Capacity` messages.
	Bounded,

	/// Drop the oldest buffered message when full.
	DropOldest,

	/// Drop the newest message when full.
	DropNewest,
}

/// A channel's backpressure policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backpressure {
	/// The policy mode.
	pub Mode:BackpressureMode,

	/// The buffer capacity; zero only when `Mode` is `None`.
	pub Capacity:u32,
}

impl Default for Backpressure {
	fn default() -> Self { Self { Mode:BackpressureMode::None, Capacity:0 } }
}

impl Backpressure {
	/// No backpressure policy.
	pub fn None() -> Self { Self::default() }
}

/// A channel's reconnect policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reconnect {
	/// Whether the channel reconnects after a drop.
	pub Enabled:bool,

	/// Maximum reconnect attempts; zero when disabled.
	pub MaxAttempts:u32,

	/// Delay between attempts in milliseconds; zero when disabled.
	pub DelayMilliseconds:u64,
}

impl Default for Reconnect {
	fn default() -> Self {
		Self { Enabled:false, MaxAttempts:0, DelayMilliseconds:0 }
	}
}

impl Reconnect {
	/// No reconnect policy.
	pub fn None() -> Self { Self::default() }
}

/// What kind of channel a `Channel` row describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChannelKind {
	/// Methods only (`Methods` non-empty, `Events` empty).
	Call,

	/// Events only (`Events` non-empty, `Methods` empty).
	Event,

	/// Both methods and events.
	Duplex,
}

/// One transport manifest row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
	/// Stable row id.
	pub ID:String,

	/// What the row describes.
	pub Kind:Kind,

	/// Which way the row flows.
	pub Direction:Direction,

	/// The primary carrier.
	pub Wire:Wire,

	/// The payload shape reference.
	pub Shape:ShapeRef,

	/// The proxy this row goes through, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Proxy:Option<ProxyRef>,

	/// The handler that serves or emits the row.
	pub Handler:HandlerRef,

	/// The effect claim the row resolves to, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub EffectClaim:Option<EffectClaimRef>,

	/// The channel this row belongs to, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ChannelId:Option<ChannelId>,

	/// Cancellation policy.
	pub Cancellation:Cancellation,

	/// Echo scheduler lane; the existing `IPC::Channel::Priority::Enum`.
	#[serde(with = "PrioritySerde")]
	pub Priority:Priority::Enum,

	/// The owning product plane.
	pub Owner:Plane,

	/// Every carrier that can carry the row; the primary `Wire` is included.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub Transports:Vec<Wire>,
}

/// One transport channel row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
	/// Stable channel id.
	pub ID:ChannelId,

	/// The primary carrier.
	pub Wire:Wire,

	/// The numeric channel id used on the wire; zero when the carrier has no
	/// numeric id.
	pub NumericId:u32,

	/// What kind of channel this is.
	pub Kind:ChannelKind,

	/// Method names the channel exposes.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub Methods:Vec<String>,

	/// Event names the channel delivers.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub Events:Vec<String>,

	/// The proxy this channel goes through, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Proxy:Option<ProxyRef>,

	/// The handler that serves the channel, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Handler:Option<HandlerRef>,

	/// Cancellation policy.
	pub Cancellation:Cancellation,

	/// Backpressure policy.
	pub Backpressure:Backpressure,

	/// Reconnect policy.
	pub Reconnect:Reconnect,
}

/// The scheduling lane name of a `Priority::Enum` value.
pub fn PriorityName(Priority:&Priority::Enum) -> &'static str {
	match Priority {
		Priority::Enum::High => "High",

		Priority::Enum::Normal => "Normal",

		Priority::Enum::Low => "Low",
	}
}

/// Parse a `Priority::Enum` from its declared lane name.
pub fn PriorityFromName(Name:&str) -> Option<Priority::Enum> {
	match Name {
		"High" => Some(Priority::Enum::High),

		"Normal" => Some(Priority::Enum::Normal),

		"Low" => Some(Priority::Enum::Low),

		_ => None,
	}
}

/// Serde adapter for `IPC::Channel::Priority::Enum`, which carries no serde
/// derive of its own and stays owned by `IPC::Channel`.
mod PrioritySerde {
	use serde::{Deserialize, Deserializer, Serializer};

	use super::{PriorityFromName, PriorityName};
	use crate::IPC::Channel::Priority;

	pub fn serialize<S>(
		Value:&Priority::Enum,

		State:S,
	) -> Result<S::Ok, S::Error>
	where
		S: Serializer, {
		State.serialize_str(PriorityName(Value))
	}

	pub fn deserialize<'de, D>(State:D) -> Result<Priority::Enum, D::Error>
	where
		D: Deserializer<'de>, {
		let Raw = String::deserialize(State)?;

		PriorityFromName(&Raw).ok_or_else(|| {
			serde::de::Error::unknown_variant(&Raw, &["High", "Normal", "Low"])
		})
	}
}
