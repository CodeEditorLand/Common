//! # Transport::Registry::Get: Struct method

impl SelectionRegistry {

	/// Gets a specific transport by name.
	pub fn Get(&self, Name:&str) -> Option<Arc<dyn StrategyTrait>> {
		self.Transports.get(Name).cloned()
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
	Strategy::{Capabilities, Metrics, ContractStrategy as StrategyTrait},
	Type,
};
