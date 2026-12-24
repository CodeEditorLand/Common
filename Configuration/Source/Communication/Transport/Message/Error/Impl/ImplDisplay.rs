//! # Transport::Error::fmtDisplay: Struct implementation

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

impl fmt::Display for Struct {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		write!(Formatter, "{}", self.FullMessage())
	}
}
