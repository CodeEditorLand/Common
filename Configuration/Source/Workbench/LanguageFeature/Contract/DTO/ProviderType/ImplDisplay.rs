//! # LanguageFeature::DTO::ProviderType::fmtDisplay: Enum implementation

impl fmt::Display for DTOProviderType {

	fn fmt(&self, f:&mut fmt::Formatter) -> fmt::Result {
		write!(f, "{:?}", self)
	}
}

use std::fmt;

use serde::{Deserialize, Serialize};

use super::DTOProviderType;
