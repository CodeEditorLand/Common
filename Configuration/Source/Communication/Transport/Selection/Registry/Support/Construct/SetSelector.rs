//! # Transport::Registry::SetSelector: Struct method

use std::{collections::HashMap, sync::Arc, time::Duration};
use crate::Transport::{
	Config, Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error, Request, Response, Selector,
	Strategy::{Capabilities, Metrics, Trait as StrategyTrait},
	Type,
};

use crate::Transport::Registry::Struct;

impl Struct {
	/// Sets the selector to use for auto-selection.
	pub fn SetSelector(&mut self, Selector:Selector::Struct) {
	self.Selector = Selector;
	}
}
