//! # Transport::Registry::GetHealthStatus: Struct method

impl Struct {
	/// Gets health status (connected/not connected) for all transports.
	pub fn GetHealthStatus(&self) -> HashMap<String, bool> {
	let mut Status = HashMap::new();

	for (Name, Transport) in &self.Transports {
		Status.insert(Name.clone(), Transport.IsConnected());
	}

	Status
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
