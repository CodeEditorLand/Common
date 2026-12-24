//! # Transport::Registry::SetSelector: Struct method

impl Struct {
	/// Sets the selector to use for auto-selection.
	pub fn SetSelector(&mut self, Selector:Selector::Struct) {
	self.Selector = Selector;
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
