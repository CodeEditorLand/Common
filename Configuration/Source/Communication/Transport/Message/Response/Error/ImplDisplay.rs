//! # Transport::Response::Error::Display: Struct implementation

impl std::fmt::Display for Struct {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{} (code: {:?})", self.Message, self.Code)?;

		if !self.Details.is_empty() {
			let mut DetailsString:Vec<String> = self
				.Details
				.iter()
				.map(|(Key, Value)| format!("{}={}", Key, Value))
				.collect();

			DetailsString.sort();

			write!(Formatter, " [{}]", DetailsString.join(", "))?;
		}

		Ok(())
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::Strategy::Code;

use super::Struct;
