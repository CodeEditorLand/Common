//! # Transport::Registry::New: Struct method

impl SelectionRegistry {
	/// Creates a new, empty transport registry.
	pub fn New() -> Self {
		Self {
			Active: None,

			Selector: Selector::SelectionSelectorRow::New(),

			Transports: BBTreeMap::new(),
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
	Registry::SelectionRegistry,
	Request,
	Response,
	Selector,
	Strategy::{Capabilities, ContractStrategy as StrategyTrait, Metrics},
	Type,
};
