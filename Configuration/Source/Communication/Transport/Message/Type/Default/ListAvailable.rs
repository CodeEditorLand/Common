//! # Transport::Type::Default::ListAvailable: Struct method

impl TypeDefault {
	/// Lists all available transports (static convenience method).
	pub fn ListAvailable() -> Vec<TransportMessageEnum> {
		TypeDefault.ListAvailableTransports()
	}
}

use crate::Transport::Type::{
	Detector,
	Detector::TypeDetector as _,
	TransportMessageEnum,
};
use super::TypeDefault;
