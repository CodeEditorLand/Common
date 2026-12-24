//! # Transport::Context::Constraints: Struct method

use std::collections::HashSet;
use crate::Transport::{
	Environment::Constraints, Environment::Info, Environment::Requirement, Type,
};

use super::Struct;

impl Struct {
	/// Gets the transport constraints.
	pub fn Constraints(&self) -> &Constraints::Struct { &self.ConstraintsInfo }
}
