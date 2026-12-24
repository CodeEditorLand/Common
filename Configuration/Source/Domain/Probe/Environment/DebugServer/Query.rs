//! # Common::Probe::DebugServer::Query: DebugServer activation, layer and port queries

/// Whether the `DebugServer` variable asks for any layer at all.
pub mod Active;

/// Whether the mode includes the Mountain layer.
pub mod MountainEnabled;

/// Whether the mode includes the Cocoon layer.
pub mod CocoonEnabled;

/// The Mountain listener port.
pub mod MountainPort;

/// The Cocoon proxy port.
pub mod CocoonPort;
