//! # Transport::Registry::GetActive: Struct method

impl SelectionRegistry {

	/// Gets the currently active transport, if any.
	pub fn GetActive(&self) -> Option<Arc<dyn StrategyTrait>> {
		self.Active.as_ref().and_then(|Name| self.Transports.get(Name)).cloned()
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
