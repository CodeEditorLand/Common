//! # Transport::Registry::List: Struct method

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
	/// Lists all registered transport names, sorted.
	pub fn List(&self) -> Vec<String> {
	let mut Names:Vec<String> = self.Transports.keys().cloned().collect();

	Names.sort();

	Names
	}
}
