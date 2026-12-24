//! # Transport::Registry::GetAllMetrics: Struct method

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
	/// Gets metrics for all registered transports.
	pub fn GetAllMetrics(&self) -> HashMap<String, Metrics::Struct> {
	let mut Metrics = HashMap::new();

	for (Name, Transport) in &self.Transports {
		Metrics.insert(Name.clone(), Transport.Metrics());
	}

	Metrics
	}
}
