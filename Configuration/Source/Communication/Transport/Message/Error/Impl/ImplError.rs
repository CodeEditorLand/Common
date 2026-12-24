//! # Transport::Error::stderrorError: Struct implementation

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

impl std::error::Error for Struct {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		self.Source
			.as_ref()
			.map(|SourceError| SourceError.as_ref() as &dyn std::error::Error)
	}
}
