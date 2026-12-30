//! # Transport::Registry::WithSelector: Struct method

impl Struct {

	/// Creates a new registry with a custom selector.
	pub fn WithSelector(Selector:Selector::Struct) -> Self {
		Self { Active:None, Selector, Transports:BBTreeMap::new() }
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
