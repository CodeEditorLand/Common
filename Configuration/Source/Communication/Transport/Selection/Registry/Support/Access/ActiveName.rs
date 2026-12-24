//! # Transport::Registry::ActiveName: Struct method

impl Struct {
	/// Gets the name of the currently active transport.
	pub fn ActiveName(&self) -> Option<&str> { self.Active.as_deref() }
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
