//! # Transport::Context::Requirement: Struct method

impl Struct {

	/// Gets the transport requirements.
	pub fn Requirement(&self) -> &Requirement::Struct { &self.RequirementInfo }
}

use std::collections::HashSet;

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};

use super::Struct;
