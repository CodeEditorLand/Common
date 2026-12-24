//! # Transport::Config::New: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Creates a new `Struct` with default values.
	pub fn New() -> Self { Self::default() }
}
