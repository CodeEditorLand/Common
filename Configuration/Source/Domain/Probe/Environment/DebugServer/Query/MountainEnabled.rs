//! # Common::Probe::DebugServer::MountainEnabled: whether the mode includes the Mountain layer

use super::super::Mode::Enum as Mode;

/// Whether the mode includes the Mountain layer.
pub fn Fn(Value:Mode) -> bool {
	matches!(Value, Mode::Mountain | Mode::Both)
}
