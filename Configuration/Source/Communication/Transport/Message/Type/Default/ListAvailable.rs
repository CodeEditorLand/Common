//! # Transport::Type::Default::ListAvailable: Struct method

impl Struct {

	/// Lists all available transports (static convenience method).
	pub fn ListAvailable() -> Vec<Enum> { Struct.ListAvailableTransports() }
}

use crate::Transport::Type::{Detector, Detector::Trait as _, Enum};

use super::Struct;
