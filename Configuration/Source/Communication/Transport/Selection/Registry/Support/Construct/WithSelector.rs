//! # Transport::Registry::WithSelector: Struct method

impl Struct {
	/// Creates a new registry with a custom selector.
	pub fn WithSelector(Selector:Selector::Struct) -> Self {
	Self { Active:None, Selector, Transports:HashMap::new() }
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
