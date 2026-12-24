//! # Debug::DTO::Breakpoint: breakpoint DTOs and their serde default

/// The base shape of a breakpoint.
#[path = "Breakpoint/Breakpoint.rs"]
pub mod Breakpoint;

/// A breakpoint in a source file.
#[path = "Breakpoint/SourceBreakpoint.rs"]
pub mod SourceBreakpoint;

/// A function breakpoint.
#[path = "Breakpoint/FunctionBreakpoint.rs"]
pub mod FunctionBreakpoint;

/// Default `Enabled` flag used when `enabled` is absent from serialized input.
#[path = "Breakpoint/DefaultTrue.rs"]
mod DefaultTrue;

/// One breakpoint stored in Mountain's debug state.
///
/// Mirrors the flat `debug:addBreakpoints` IPC argument shape.
#[path = "Breakpoint/BreakpointEntry.rs"]
pub mod BreakpointEntry;
