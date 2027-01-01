//! # Transport::Request::WithTransportHint: Struct method

impl MessageRequestRow {
	/// Sets the preferred transport type.
	pub fn WithTransportHint(
		mut self,

		TransportKind: Type::TransportMessageEnum,
	) -> Self {
		self.TransportHint = Some(TransportKind);

		self
	}
}

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};
use super::super::MessageRequestRow;
