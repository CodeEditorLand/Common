//! # Common::Probe::DebugServer::Constants: the DebugServer variable names and default ports

/// The environment variable that selects the debug-server layers.
pub mod Variable;

/// The Mountain-specific port override variable.
pub mod PortMountainVariable;

/// The shared Mountain port fallback variable.
pub mod PortVariable;

/// The Cocoon proxy port variable.
pub mod PortCocoonVariable;

/// The Mountain listener port when neither variable is set.
pub mod DefaultPortMountain;

/// The Cocoon proxy port when the variable is not set.
pub mod DefaultPortCocoon;
