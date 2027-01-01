//! # Transport::Registry::SetSelector: Struct method

impl SelectionRegistry {

	/// Sets the selector to use for auto-selection.
	pub fn SetSelector(&mut self, Selector:Selector::SelectionSelectorRow) {
		self.Selector = Selector;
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
