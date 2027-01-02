//! # IPC::Descriptor::Row: one typed IPC/channel/dispatch descriptor row
//!
//! ## Contract
//!
//! - `Struct`: one descriptor row for a Channel, SkyEvent, Route, Binding,
//!   Renderer or CommandSpec, plus metadata rows for TypeScript alias spelling,
//!   dispatch tier gates, runtime-only high-frequency wires and custom dispatch
//!   targets. Channel and Event rows carry identity/wire/priority/direction;
//!   Route rows carry one closed `Route` payload; Binding and Renderer rows
//!   carry their closed payloads; `Dispatch`, `Target`, `HighFrequency` and
//!   `Command` are used by the channel-dispatch/command row slice and by the
//!   metadata rows (`Target` holds the TypeScript spelling, custom target,
//!   handler export path or human detail; `Context`/`Arguments` carry the
//!   handler/custom call shape).
//! - `Kind`, `Priority`, `Direction`, `Dispatch`, `Route`, `Binding`,
//!   `Renderer`: closed enums owned here, plain data with no Element dependency.
//! - Constructors `Channel`, `Channel_Owned`, `With_Command`, `Event`, `Alias`,
//!   `Predicate`, `Tier`, `Swallow`, `StockChannel`, `DisabledWire`, `Pinned`,
//!   `ChannelEvent`, `RendererSend`, `RendererEvent`, `RendererInternal`,
//!   `Ts_Alias` (TypeScript spelling metadata for one channel variant),
//!   `Dispatch_Gate` (a `FamilyRoutesToNode` tier-gate prefix),
//!   `High_Frequency_Wire` (a runtime-only high-frequency wire),
//!   `Custom_Target` (a wire-to-target typed custom dispatch body with its
//!   Context/Arguments shape) and `Handler_Signature` (a MountainHandler
//!   wire's export target, Async/Sync and Context/Arguments): build one row;
//!   `Channel_Owned` carries dispatch/target/high-frequency and
//!   `With_Command` attaches a `CommandSpec` to a Channel row.
//!
//! ## Limits
//!
//! - Data only; table construction/lookup lives in `Table`, validation in
//!   `Validate`. Existing carriers remain live projections until their cutover
//!   lands.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
	Channel,
	Event,
	Route,
	Binding,
	Renderer,
	AliasSpelling,
	DispatchGate,
	HighFrequencyWire,
	CustomTarget,
	HandlerSignature,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Priority {
	High,
	Normal,
	Low,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
	Bidirectional,
	HostToClient,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dispatch {
	MountainHandler,
	MountainPrefixArm,
	NodeTier,
	CocoonBridge,
	DiscardAck,
	Disabled,
	Custom,
	Stub,
	Unimplemented,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Route {
	Alias { Channel: &'static str, Prefix: &'static str },
	Predicate { Prefix: &'static str },
	Tier { Prefix: &'static str, Capability: &'static str },
	Swallow { Channel: &'static str, Kind: &'static str, Owner: &'static str },
	StockChannel { Channel: &'static str, Reason: &'static str },
	DisabledWire { Wire: &'static str, Reason: &'static str },
	Pinned { Prefix: &'static str },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Binding {
	ChannelEvent { Channel: &'static str, Event: &'static str, Wire: &'static str },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Renderer {
	Send { Name: &'static str, Wire: &'static str },
	Event { Name: &'static str, Wire: &'static str },
	Internal { Name: &'static str },
}

/// One authored command argument shape (reserved for CommandSpec rows).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandArg {
	pub Name: &'static str,
	pub Source: &'static str,
	pub Kind: &'static str,
	pub Required: bool,
}

/// One authored command specification (reserved for CommandSpec rows).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandSpec {
	pub Channel: &'static str,
	pub Args: &'static [CommandArg],
	pub ResultLayout: &'static str,
	pub Target: &'static str,
	pub Capability: &'static str,
	pub Context: &'static str,
	pub Contract: &'static str,
}

/// One descriptor row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Struct {
	pub Kind: Kind,
	pub Key: &'static str,
	pub Variant: &'static str,
	pub Wire: &'static str,
	pub Priority: Priority,
	pub Direction: Direction,
	pub Dispatch: Option<Dispatch>,
	pub Target: &'static str,
	pub Context: &'static str,
	pub Arguments: &'static str,
	pub HighFrequency: bool,
	pub Detail: &'static str,
	pub Route: Option<Route>,
	pub Binding: Option<Binding>,
	pub Renderer: Option<Renderer>,
	pub Command: Option<CommandSpec>,
}

const fn Empty(Kind: Kind, Key: &'static str, Variant: &'static str, Wire: &'static str, Detail: &'static str) -> Struct {
	Struct {
		Kind,
		Key,
		Variant,
		Wire,
		Priority: Priority::Normal,
		Direction: Direction::Bidirectional,
		Dispatch: None,
		Target: "",
		Context: "",
		Arguments: "",
		HighFrequency: false,
		Detail,
		Route: None,
		Binding: None,
		Renderer: None,
		Command: None,
	}
}

pub const fn Channel(Variant: &'static str, Wire: &'static str, Priority: Priority) -> Struct {
	let mut Row = Empty(Kind::Channel, Variant, Variant, Wire, "Channel");
	Row.Priority = Priority;
	Row
}

pub const fn Channel_Owned(
	Variant: &'static str,
	Wire: &'static str,
	Priority: Priority,
	Dispatch: Dispatch,
	Target: &'static str,
	HighFrequency: bool,
) -> Struct {
	let mut Row = Empty(Kind::Channel, Variant, Variant, Wire, "Channel");
	Row.Priority = Priority;
	Row.Dispatch = Some(Dispatch);
	Row.Target = Target;
	Row.HighFrequency = HighFrequency;
	Row
}

pub const fn With_Command(Row: Struct, Command: CommandSpec) -> Struct {
	let mut Out = Row;
	Out.Command = Some(Command);
	Out
}

pub const fn Event(Variant: &'static str, Wire: &'static str) -> Struct {
	let mut Row = Empty(Kind::Event, Variant, Variant, Wire, "SkyEvent");
	Row.Direction = Direction::HostToClient;
	Row
}

pub const fn Alias(Channel: &'static str, Prefix: &'static str) -> Struct {
	let mut Row = Empty(Kind::Route, Channel, Channel, Prefix, "Alias");
	Row.Route = Some(Route::Alias { Channel, Prefix });
	Row
}

pub const fn Predicate(Prefix: &'static str) -> Struct {
	let mut Row = Empty(Kind::Route, Prefix, Prefix, "", "Predicate");
	Row.Route = Some(Route::Predicate { Prefix });
	Row
}

pub const fn Tier(Prefix: &'static str, Capability: &'static str) -> Struct {
	let mut Row = Empty(Kind::Route, Prefix, Prefix, "", "Tier");
	Row.Route = Some(Route::Tier { Prefix, Capability });
	Row
}

pub const fn Swallow(Channel: &'static str, Kind: &'static str, Owner: &'static str) -> Struct {
	let mut Row = Empty(Kind::Route, Channel, Channel, "", "Swallow");
	Row.Route = Some(Route::Swallow { Channel, Kind, Owner });
	Row
}

pub const fn StockChannel(Channel: &'static str, Reason: &'static str) -> Struct {
	let mut Row = Empty(Kind::Route, Channel, Channel, "", "StockChannel");
	Row.Route = Some(Route::StockChannel { Channel, Reason });
	Row
}

pub const fn DisabledWire(Wire: &'static str, Reason: &'static str) -> Struct {
	let mut Row = Empty(Kind::Route, Wire, Wire, Wire, "DisabledWire");
	Row.Route = Some(Route::DisabledWire { Wire, Reason });
	Row
}

pub const fn Pinned(Prefix: &'static str) -> Struct {
	let mut Row = Empty(Kind::Route, Prefix, Prefix, "", "Pinned");
	Row.Route = Some(Route::Pinned { Prefix });
	Row
}

pub const fn ChannelEvent(Channel: &'static str, Event: &'static str, Wire: &'static str) -> Struct {
	let mut Row = Empty(Kind::Binding, Event, Event, Wire, "ChannelEvent");
	Row.Binding = Some(Binding::ChannelEvent { Channel, Event, Wire });
	Row
}

pub const fn RendererSend(Name: &'static str, Wire: &'static str) -> Struct {
	let mut Row = Empty(Kind::Renderer, Name, Name, Wire, "RendererSend");
	Row.Renderer = Some(Renderer::Send { Name, Wire });
	Row
}

pub const fn RendererEvent(Name: &'static str, Wire: &'static str) -> Struct {
	let mut Row = Empty(Kind::Renderer, Name, Name, Wire, "RendererEvent");
	Row.Renderer = Some(Renderer::Event { Name, Wire });
	Row
}

pub const fn RendererInternal(Name: &'static str) -> Struct {
	let mut Row = Empty(Kind::Renderer, Name, Name, Name, "RendererInternal");
	Row.Renderer = Some(Renderer::Internal { Name });
	Row
}

pub const fn Ts_Alias(Variant: &'static str, Ts_Alias: &'static str) -> Struct {
	let mut Row = Empty(Kind::AliasSpelling, Variant, Variant, "", "AliasSpelling");
	Row.Target = Ts_Alias;
	Row
}

pub const fn Dispatch_Gate(Prefix: &'static str) -> Struct {
	Empty(Kind::DispatchGate, Prefix, Prefix, "", "DispatchGate")
}

pub const fn High_Frequency_Wire(Wire: &'static str) -> Struct {
	Empty(Kind::HighFrequencyWire, Wire, Wire, Wire, "HighFrequencyWire")
}

pub const fn Custom_Target(
	Wire: &'static str,
	Target: &'static str,
	Context: &'static str,
	Arguments: &'static str,
) -> Struct {
	let mut Row = Empty(Kind::CustomTarget, Wire, Wire, Wire, "CustomTarget");
	Row.Target = Target;
	Row.Context = Context;
	Row.Arguments = Arguments;
	Row
}

pub const fn Handler_Signature(
	Wire: &'static str,
	Target: &'static str,
	Asyncness: &'static str,
	Context: &'static str,
	Arguments: &'static str,
) -> Struct {
	let mut Row = Empty(Kind::HandlerSignature, Wire, Asyncness, Wire, "HandlerSignature");
	Row.Target = Target;
	Row.Context = Context;
	Row.Arguments = Arguments;
	Row
}
