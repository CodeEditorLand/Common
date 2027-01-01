//! # Transport::Config::WithForbiddenTransport: Struct method

impl MessageConfiguration {
	/// Alias for `AddForbiddenTransport`.
	pub fn WithForbiddenTransport(
		self,

		TransportKind: Type::TransportMessageEnum,
	) -> Self {
		self.AddForbiddenTransport(TransportKind)
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;
use super::super::MessageConfiguration;
