//! # Transport::Config::WithForbiddenTransport: Struct method

impl Struct {

	/// Alias for `AddForbiddenTransport`.
	pub fn WithForbiddenTransport(self, TransportKind:Type::Enum) -> Self {
		self.AddForbiddenTransport(TransportKind)
	}
}

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::Struct;
