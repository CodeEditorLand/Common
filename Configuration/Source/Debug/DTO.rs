//! # Debug::DTO: debug session, breakpoint and adapter data transfer objects
//!
//! ## Contract
//!
//! - `DebugConfigurationProviderTriggerKind`, `DebugSessionCustomEvent` and
//!   `DebugAdapterDescriptor`: serializable carriers for the debug surface,
//!   fields serialised `camelCase`.
//! - `DebugConfigurationProviderTriggerKind`: fixed discriminant enum mirroring
//!   VS Code's enum.
//! - `DebugSession`, `Breakpoint`, `SourceBreakpoint`, `FunctionBreakpoint`,
//!   `DebugAdapterExecutable`, `DebugAdapterServer`,
//!   `DebugAdapterNamedPipeServer`, `DebugStackFrame`, `DebugThread`,
//!   `DebugScope` and `DebugVariable`: serializable shapes for the `debug`
//!   namespace.
//! - `DebugSessionOptions` and `DebugConsoleMessage`: the start-session options
//!   and debug-console message shapes.
//! - `BreakpointEntry`: the flat `debug:addBreakpoints` wire shape (`id`,
//!   `kind`, `uri`, `line`, `column`, `enabled`), with `Kind`, `URI`, `Line`
//!   and `Column` defaulted when absent and `Enabled` defaulting to `true`
//!   (mechanism: serde defaults). `Raw` is never serialized: it is the
//!   round-trip payload the store preserves.
//! - `MUST NOT` renumber the trigger-kind enum: Cocoon reads the discriminant
//!   as a wire contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not implement the Debug Adapter Protocol: DAP requests and responses
//!   cross the `sky://debug/dap-message` wire as opaque values.
//! - Does not validate debug configurations or adapter descriptors: the adapter
//!   owns their semantics.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// When a debug configuration provider is invoked.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DebugConfigurationProviderTriggerKind {
	/// The provider is asked for initial configurations.
	Initial = 1,

	/// The provider is asked for dynamic configurations.
	Dynamic = 2,
}

/// One running debug session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugSession {
	/// The session's identifier.
	pub ID:String,

	/// The session's debug type.
	pub Type:String,

	/// The session's display name.
	pub Name:String,

	/// The workspace folder URI, when the session has one.
	pub WorkspaceFolder:Option<String>,

	/// The session's configuration.
	pub Configuration:Option<Value>,
}

/// The base shape of a breakpoint.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Breakpoint {
	/// The breakpoint's identifier.
	pub ID:String,

	/// Whether the breakpoint is enabled.
	pub Enabled:bool,

	/// The breakpoint's condition, when one is set.
	pub Condition:Option<String>,

	/// The breakpoint's hit condition, when one is set.
	pub HitCondition:Option<String>,

	/// The breakpoint's log message, when one is set.
	pub LogMessage:Option<String>,
}

/// A breakpoint in a source file.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SourceBreakpoint {
	/// The breakpoint's base fields.
	pub Breakpoint:Breakpoint,

	/// The source URI.
	pub URI:String,

	/// The breakpoint's line.
	pub Line:u32,

	/// The breakpoint's optional column.
	pub Column:Option<u32>,
}

/// A function breakpoint.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FunctionBreakpoint {
	/// The breakpoint's base fields.
	pub Breakpoint:Breakpoint,

	/// The function name to break on.
	pub FunctionName:String,
}

/// An executable debug adapter descriptor.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugAdapterExecutable {
	/// The executable's command.
	pub Command:String,

	/// The command's arguments.
	pub Args:Vec<String>,

	/// The command's environment.
	pub Env:Option<Value>,

	/// The adapter's working directory.
	pub CWD:Option<String>,
}

/// A server debug adapter descriptor.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugAdapterServer {
	/// The server's host.
	pub Host:String,

	/// The server's port.
	pub Port:u16,
}

/// A named-pipe debug adapter descriptor.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugAdapterNamedPipeServer {
	/// The named pipe's path.
	pub Path:String,
}

/// A debug adapter descriptor, one of the three transport shapes.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DebugAdapterDescriptor {
	/// An executable adapter.
	Executable(DebugAdapterExecutable),

	/// A server adapter.
	Server(DebugAdapterServer),

	/// A named-pipe adapter.
	NamedPipeServer(DebugAdapterNamedPipeServer),
}

/// One debug stack frame.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugStackFrame {
	/// The frame's identifier.
	pub ID:u32,

	/// The frame's thread identifier.
	pub ThreadID:u32,

	/// The frame's display name.
	pub Name:String,

	/// The source URI.
	pub SourceURI:Option<String>,

	/// The source line.
	pub Line:u32,

	/// The source column.
	pub Column:u32,
}

/// One debug thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugThread {
	/// The thread's identifier.
	pub ID:u32,

	/// The thread's display name.
	pub Name:String,
}

/// One debug scope.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugScope {
	/// The scope's display name.
	pub Name:String,

	/// The scope's variables reference.
	pub VariablesReference:u32,

	/// Whether the scope is expensive to evaluate.
	pub Expensive:bool,
}

/// One debug variable.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugVariable {
	/// The variable's display name.
	pub Name:String,

	/// The variable's value text.
	pub Value:String,

	/// The variable's type name.
	pub Type:Option<String>,

	/// The variable's variables reference, when it is expandable.
	pub VariablesReference:Option<u32>,
}

/// A custom debug session event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugSessionCustomEvent {
	/// The session that emitted the event.
	pub SessionID:String,

	/// The event's name.
	pub Event:String,

	/// The event's body.
	pub Body:Option<Value>,
}

/// Options for starting one debug session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugSessionOptions {
	/// The session that owns this session, when it is a child.
	pub ParentSessionID:Option<String>,

	/// Whether the parent session owns the child's lifecycle.
	pub LifecycleManagedByParent:Option<bool>,

	/// Whether the session runs without debugging.
	pub NoDebug:Option<bool>,

	/// Whether the debug UI is suppressed.
	pub SuppressDebugUI:Option<bool>,

	/// The console mode.
	pub ConsoleMode:Option<String>,

	/// The test run identifier, when the session serves a test run.
	pub TestRunID:Option<String>,
}

/// One debug-console message.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DebugConsoleMessage {
	/// The message text.
	pub Message:String,

	/// The message's severity.
	pub Severity:Option<u8>,

	/// The message's source.
	pub Source:Option<String>,

	/// The message's category.
	pub Category:Option<String>,
}

/// Default `Enabled` flag used when `enabled` is absent from serialized input.
fn DefaultTrue() -> bool { true }

/// One breakpoint stored in Mountain's debug state.
///
/// Mirrors the flat `debug:addBreakpoints` IPC argument shape.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BreakpointEntry {
	/// Opaque identifier assigned by VS Code (a UUID string).
	#[serde(rename = "id")]
	pub ID:String,

	/// Breakpoint kind: `source`, `function`, `data`, etc.
	#[serde(default)]
	pub Kind:String,

	/// Source URI string (present for source breakpoints).
	#[serde(default, rename = "uri")]
	pub URI:String,

	/// One-based line number (present for source breakpoints).
	#[serde(default)]
	pub Line:u64,

	/// One-based column (optional, source breakpoints).
	#[serde(default)]
	pub Column:Option<u64>,

	/// Whether the breakpoint is currently enabled.
	#[serde(default = "DefaultTrue")]
	pub Enabled:bool,

	/// Raw JSON value of the full breakpoint payload, preserved so
	/// `debug:getBreakpoints` can round-trip the original shape.
	#[serde(skip)]
	pub Raw:Value,
}
