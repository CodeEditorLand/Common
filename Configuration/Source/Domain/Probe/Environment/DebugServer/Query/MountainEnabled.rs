//! # Common::Probe::DebugServer::MountainEnabled: whether the mode includes the Mountain layer

/// Whether the mode includes the Mountain layer.
pub fn Fn(Value: Mode) -> bool { matches!(Value, Mode::Mountain | Mode::Both) }

use super::super::Mode::DebugServerModeEnum as Mode;
