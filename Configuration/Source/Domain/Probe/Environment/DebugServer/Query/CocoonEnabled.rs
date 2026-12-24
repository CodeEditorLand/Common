//! # Common::Probe::DebugServer::CocoonEnabled: whether the mode includes the Cocoon layer

use super::super::Mode::Enum as Mode;

/// Whether the mode includes the Cocoon layer.
pub fn Fn(Value:Mode) -> bool {
	matches!(Value, Mode::Cocoon | Mode::Both)
}
