//! # Transport::Registry::List: Struct method

impl SelectionRegistry {
	/// Lists all registered transport names, sorted.
	pub fn List(&self) -> Vec<String> {
		let mut Names: Vec<String> = self.Transports.keys().cloned().collect();

		Names.sort();

		Names
	}
}

use std::{sync::Arc, time::Duration};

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
