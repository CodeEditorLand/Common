//! # Transport::Registry::Get: Struct method

impl Struct {
	/// Gets a specific transport by name.
	pub fn Get(&self, Name:&str) -> Option<Arc<dyn StrategyTrait>> {
	self.Transports.get(Name).cloned()
	}
}

use std::{collections::HashMap, sync::Arc, time::Duration};
use crate::Transport::{
	Config, Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error, Request, Response, Selector,
	Strategy::{Capabilities, Metrics, Trait as StrategyTrait},
	Type,
};

use crate::Transport::Registry::Struct;
