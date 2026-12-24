//! # Transport::Context::Environment: Struct method

use std::collections::HashSet;
use crate::Transport::{
	Environment::Constraints, Environment::Info, Environment::Requirement, Type,
};

use super::Struct;

impl Struct {
	/// Gets the environment information.
	pub fn Environment(&self) -> &Info::Struct { &self.EnvironmentInfo }
}
