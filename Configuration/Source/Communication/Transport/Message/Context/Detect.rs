//! # Transport::Context::Detect: Struct method

use std::collections::HashSet;
use crate::Transport::{
	Environment::Constraints, Environment::Info, Environment::Requirement, Type,
};

use super::Struct;

impl Struct {
	/// Detects the current environment and creates a context with default
	/// requirements.
	pub fn Detect() -> Self {
	Self::New(
		Type::Default::Struct::DetectEnvironment(),
		Requirement::Struct::default(),
		Constraints::Struct::default(),
	)
	}
}
