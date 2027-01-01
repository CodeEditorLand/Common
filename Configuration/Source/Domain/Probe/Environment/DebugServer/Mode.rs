//! # Common::Probe::DebugServer::Mode: the debug-server layers selected by `DebugServer`

/// The debug-server layers selected by `DebugServer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugServerModeEnum {

	/// No layer.
	Off,

	/// Mountain layer only.
	Mountain,

	/// Cocoon layer only.
	Cocoon,

	/// Both layers.
	Both,
}

/// Parse the `DebugServer` variable into a `Mode`, defaulting to `Off`.
pub mod Parse;
