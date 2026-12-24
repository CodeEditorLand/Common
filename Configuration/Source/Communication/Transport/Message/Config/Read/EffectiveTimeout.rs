//! # Transport::Config::EffectiveTimeout: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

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
