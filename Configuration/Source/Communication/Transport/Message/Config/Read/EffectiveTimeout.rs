//! # Transport::Config::EffectiveTimeout: Struct method

impl Struct {

	/// Gets the effective timeout for a request, considering request-specific
	/// overrides.
	pub fn EffectiveTimeout(
		&self,

		RequestTimeoutMilliseconds:Option<u64>,
	) -> Duration {
		RequestTimeoutMilliseconds
			.map(Duration::from_millis)
			.unwrap_or(self.DefaultTimeout)
	}
}

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::Struct;
