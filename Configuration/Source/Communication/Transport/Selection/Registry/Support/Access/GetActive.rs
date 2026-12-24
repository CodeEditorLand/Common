//! # Transport::Registry::GetActive: Struct method

impl Struct {
	/// Gets the currently active transport, if any.
	pub fn GetActive(&self) -> Option<Arc<dyn StrategyTrait>> {
	self.Active.as_ref().and_then(|Name| self.Transports.get(Name)).cloned()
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
