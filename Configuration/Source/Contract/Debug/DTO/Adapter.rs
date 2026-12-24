//! # Debug::DTO::Adapter: debug-adapter descriptor and server DTOs

/// An executable debug adapter descriptor.
#[path = "Adapter/DebugAdapterExecutable.rs"]
pub mod DebugAdapterExecutable;

/// A server debug adapter descriptor.
#[path = "Adapter/DebugAdapterServer.rs"]
pub mod DebugAdapterServer;

/// A named-pipe debug adapter descriptor.
#[path = "Adapter/DebugAdapterNamedPipeServer.rs"]
pub mod DebugAdapterNamedPipeServer;

/// A debug adapter descriptor, one of the three transport shapes.
#[path = "Adapter/DebugAdapterDescriptor.rs"]
pub mod DebugAdapterDescriptor;
