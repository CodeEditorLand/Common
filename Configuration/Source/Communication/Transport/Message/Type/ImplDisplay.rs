//! # Transport::Type::fmtDisplay: Enum implementation

impl fmt::Display for TransportMessageEnum {
	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsString())
	}
}

use std::fmt;

use serde::{Deserialize, Serialize};

use super::TransportMessageEnum;
