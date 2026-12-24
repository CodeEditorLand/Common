//! # Transport::Timestamp::System::GeneratorTrait: Struct implementation

use std::time::{SystemTime, UNIX_EPOCH};
use crate::Transport::Timestamp::Generator;

use super::Struct;

impl Generator::Trait for Struct {
	fn Now() -> super::Type {
		SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|Duration| Duration.as_micros() as super::Type)
			.unwrap_or(0)
	}
}
