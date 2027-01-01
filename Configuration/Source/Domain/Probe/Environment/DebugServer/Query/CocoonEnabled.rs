//! # Common::Probe::DebugServer::CocoonEnabled: whether the mode includes the Cocoon layer

/// Whether the mode includes the Cocoon layer.
pub fn Fn(Value: Mode) -> bool { matches!(Value, Mode::Cocoon | Mode::Both) }

use super::super::Mode::DebugServerModeEnum as Mode;
