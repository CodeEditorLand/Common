//! # Transport::Error::fmtDisplay: Struct implementation

impl fmt::Display for Struct {

	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		write!(Formatter, "{}", self.FullMessage())
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::Struct;
