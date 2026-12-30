//! # Transport::Registry::New: Struct method

impl Struct {

	/// Creates a new, empty transport registry.
	pub fn New() -> Self {
		Self {
			Active:None,

			Selector:Selector::Struct::New(),

			Transports:BBTreeMap::new(),
		}
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::unsync::BBTreeMap;

use crate::Transport::{
	Config,
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error,
	Registry::Struct,
	Request,
	Response,
	Selector,
	Strategy::{Capabilities, Metrics, Trait as StrategyTrait},
	Type,
};
