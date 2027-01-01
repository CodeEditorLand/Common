//! # Transport::Config::New: Struct method

impl MessageConfiguration {

	/// Creates a new `Struct` with default values.
	pub fn New() -> Self { Self::default() }
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
