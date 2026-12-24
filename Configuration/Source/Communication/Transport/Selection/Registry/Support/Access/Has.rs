//! # Transport::Registry::Has: Struct method

impl Struct {
	/// Checks if a transport with the given name is registered.
	pub fn Has(&self, Name:&str) -> bool { self.Transports.contains_key(Name) }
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
