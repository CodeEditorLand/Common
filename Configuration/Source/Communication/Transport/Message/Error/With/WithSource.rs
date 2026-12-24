//! # Transport::Error::WithSource: Struct method

use std::fmt;
use crate::Transport::Strategy::Code;

use super::super::Struct;

impl Struct {
	/// Sets the underlying source error.
	pub fn WithSource(
	mut self,

	SourceError:impl std::error::Error + Send + Sync + 'static,
	) -> Self {
	self.Source = Some(Box::new(SourceError));

	self
	}
}
