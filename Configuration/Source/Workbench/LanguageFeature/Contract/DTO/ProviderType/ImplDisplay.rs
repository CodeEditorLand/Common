//! # LanguageFeature::DTO::ProviderType::fmtDisplay: Enum implementation

impl fmt::Display for Enum {

	fn fmt(&self, f:&mut fmt::Formatter) -> fmt::Result {
		write!(f, "{:?}", self)
	}
}

use std::fmt;

use serde::{Deserialize, Serialize};

use super::Enum;
