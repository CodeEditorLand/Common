//! # Debug::DTO: debug session, breakpoint and adapter data transfer objects
//!
//! ## Contract
//!
//! - `Session::DebugConfigurationProviderTriggerKind::Enum`,
//!   `Session::DebugSessionCustomEvent::Struct` and
//!   `Adapter::DebugAdapterDescriptor::Enum`: serializable carriers for the
//!   debug surface, fields serialised `camelCase`.
//! - `Session::DebugConfigurationProviderTriggerKind::Enum`: fixed discriminant
//!   enum mirroring VS Code's enum.
//! - `Session::DebugSession::Struct`, `Breakpoint::Breakpoint::Struct`,
//!   `Breakpoint::Breakpoint::Struct::SourceBreakpoint::Struct`,
//!   `Breakpoint::Breakpoint::Struct::FunctionBreakpoint::Struct`,
//!   `Adapter::DebugAdapterExecutable::Struct`,
//!   `Adapter::DebugAdapterServer::Struct`,
//!   `Adapter::DebugAdapterNamedPipeServer::Struct`,
//!   `Inspect::DebugStackFrame::Struct`, `Inspect::DebugThread::Struct`,
//!   `Inspect::DebugScope::Struct` and `Inspect::DebugVariable::Struct`:
//!   serializable shapes for the `debug` namespace.
//! - `Session::DebugSessionOptions::Struct` and
//!   `Session::DebugConsoleMessage::Struct`: the start-session options and
//!   debug-console message shapes.
//! - `Breakpoint::Breakpoint::Struct::BreakpointEntry::Struct`: the flat
//!   `debug:addBreakpoints` wire shape (`id`, `kind`, `uri`, `line`, `column`,
//!   `enabled`), with `Kind`, `URI`, `Line` and `Column` defaulted when absent
//!   and `Enabled` defaulting to `true` (mechanism: serde defaults). `Raw` is
//!   never serialized: it is the round-trip payload the store preserves.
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

/// debug session and console DTOs
#[path = "DTO/Session.rs"]
pub mod Session;

/// debug stack-frame, thread, scope and variable DTOs
#[path = "DTO/Inspect.rs"]
pub mod Inspect;

/// breakpoint DTOs and their serde default
#[path = "DTO/Breakpoint.rs"]
pub mod Breakpoint;

/// debug-adapter descriptor and server DTOs
#[path = "DTO/Adapter.rs"]
pub mod Adapter;
