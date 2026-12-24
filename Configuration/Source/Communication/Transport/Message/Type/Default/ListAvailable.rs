//! # Transport::Type::Default::ListAvailable: Struct method

use crate::Transport::Type::{Detector, Detector::Trait as _, Enum};

use super::Struct;

impl Struct {
	/// Lists all available transports (static convenience method).
	pub fn ListAvailable() -> Vec<Enum> { Struct.ListAvailableTransports() }
}
