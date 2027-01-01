//! # Transport::Registry::ActiveName: Struct method

impl SelectionRegistry {

	/// Gets the name of the currently active transport.
	pub fn ActiveName(&self) -> Option<&str> { self.Active.as_deref() }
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
