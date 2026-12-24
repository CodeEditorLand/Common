//! # Debug::DTO::Breakpoint: breakpoint DTOs and their serde default

/// The base shape of a breakpoint.
pub mod Breakpoint;

/// A breakpoint in a source file.
pub mod SourceBreakpoint;

/// A function breakpoint.
pub mod FunctionBreakpoint;

/// Default `Enabled` flag used when `enabled` is absent from serialized input.
mod DefaultTrue;

/// One breakpoint stored in Mountain's debug state.
///
/// Mirrors the flat `debug:addBreakpoints` IPC argument shape.
pub mod BreakpointEntry;
