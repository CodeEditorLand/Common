//! # Debug::DTO::Adapter: debug-adapter descriptor and server DTOs

/// An executable debug adapter descriptor.
pub mod DebugAdapterExecutable;

/// A server debug adapter descriptor.
pub mod DebugAdapterServer;

/// A named-pipe debug adapter descriptor.
pub mod DebugAdapterNamedPipeServer;

/// A debug adapter descriptor, one of the three transport shapes.
pub mod DebugAdapterDescriptor;
