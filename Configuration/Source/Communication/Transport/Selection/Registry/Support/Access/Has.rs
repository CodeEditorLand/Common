//! # Transport::Registry::Has: Struct method

impl SelectionRegistry {
	/// Checks if a transport with the given name is registered.
	pub fn Has(&self, Name: &str) -> bool { self.Transports.contains_key(Name) }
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
