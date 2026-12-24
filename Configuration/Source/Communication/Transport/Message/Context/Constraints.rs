//! # Transport::Context::Constraints: Struct method

impl Struct {
	/// Gets the transport constraints.
	pub fn Constraints(&self) -> &Constraints::Struct { &self.ConstraintsInfo }
}

use std::collections::HashSet;
use crate::Transport::{
	Environment::Constraints, Environment::Info, Environment::Requirement, Type,
};

use super::Struct;
