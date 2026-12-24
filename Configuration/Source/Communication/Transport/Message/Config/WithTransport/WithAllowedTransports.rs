//! # Transport::Config::WithAllowedTransports: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Sets the allowed transport types for auto-selection.
	pub fn WithAllowedTransports(mut self, Transports:Vec<Type::Enum>) -> Self {
	self.AllowedTransports = Transports;

	self
	}
}
