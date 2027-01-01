//! # Transport::Registry::WithSelector: Struct method

impl SelectionRegistry {
	/// Creates a new registry with a custom selector.
	pub fn WithSelector(Selector: Selector::SelectionSelectorRow) -> Self {
		Self { Active: None, Selector, Transports: BBTreeMap::new() }
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::unsync::BBTreeMap;

use crate::Transport::{
	Config,
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error,
	Registry::SelectionRegistry,
	Request,
	Response,
	Selector,
	Strategy::{Capabilities, ContractStrategy as StrategyTrait, Metrics},
	Type,
};
