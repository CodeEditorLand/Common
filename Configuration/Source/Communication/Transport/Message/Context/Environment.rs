//! # Transport::Context::Environment: Struct method

impl Struct {

	/// Gets the environment information.
	pub fn Environment(&self) -> &Info::Struct { &self.EnvironmentInfo }
}

use std::collections::HashSet;

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};

use super::Struct;
