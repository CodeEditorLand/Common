//! # Transport::Timestamp::System::GeneratorTrait: Struct implementation

impl Generator::Trait for Struct {

	fn Now() -> super::super::Type {
		SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|Duration| Duration.as_micros() as super::super::Type)
			.unwrap_or(0)
	}
}

use std::time::{SystemTime, UNIX_EPOCH};

use crate::Transport::Timestamp::Generator;

use super::Struct;
