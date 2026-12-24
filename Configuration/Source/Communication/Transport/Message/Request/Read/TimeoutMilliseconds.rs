//! # Transport::Request::TimeoutMilliseconds: Struct method

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;

impl Struct {
	/// Gets the timeout from metadata, if present.
	pub fn TimeoutMilliseconds(&self) -> Option<u64> {
	C!(Meta_Option(self.Metadata, "timeout_ms"))
	}
}
