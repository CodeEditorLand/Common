//! # Transport::Response::IsError: Struct method

impl Struct {

	/// Checks if this response is an error.
	pub fn IsError(&self) -> bool { !self.Success }
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, Struct};
