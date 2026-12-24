//! # Transport::Registry::New: Struct method

use std::{collections::HashMap, sync::Arc, time::Duration};
use crate::Transport::{
	Config, Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error, Request, Response, Selector,
	Strategy::{Capabilities, Metrics, Trait as StrategyTrait},
	Type,
};

use crate::Transport::Registry::Struct;

impl Struct {
	/// Creates a new, empty transport registry.
	pub fn New() -> Self {
	Self {
		Active:None,

		Selector:Selector::Struct::New(),

		Transports:HashMap::new(),
	}
	}
}
