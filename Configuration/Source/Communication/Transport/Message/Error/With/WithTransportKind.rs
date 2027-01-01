//! # Transport::Error::WithTransportKind: Struct method

impl MessageErrorRow {

	/// Sets the transport type on this error.
	pub fn WithTransportKind(mut self, TransportKind:&str) -> Self {
		self.TransportKind = TransportKind.to_string();

		self
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::MessageErrorRow;
