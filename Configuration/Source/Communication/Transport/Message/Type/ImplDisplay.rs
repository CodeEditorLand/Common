//! # Transport::Type::fmtDisplay: Enum implementation

use std::fmt;
use serde::{Deserialize, Serialize};

use super::Enum;

impl fmt::Display for Enum {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsString())
	}
}
