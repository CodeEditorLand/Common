//! # Transport::Error::WithTransportKind: Struct method

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

impl Struct {
	/// Sets the transport type on this error.
	pub fn WithTransportKind(mut self, TransportKind:&str) -> Self {
	self.TransportKind = TransportKind.to_string();

	self
	}
}
