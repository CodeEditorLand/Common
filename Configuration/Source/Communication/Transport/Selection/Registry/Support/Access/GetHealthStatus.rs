//! # Transport::Registry::GetHealthStatus: Struct method

impl Struct {
	/// Gets health status (connected/not connected) for all transports.
	pub fn GetHealthStatus(&self) -> BBTreeMap<String, bool> {
		let mut Status = BBTreeMap::new();

		for (Name, Transport) in &self.Transports {
			Status.insert(Name.clone(), Transport.IsConnected());
		}

		Status
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::unsync::BBTreeMap;

use crate::Transport::{
	Config,
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error,
	Registry::Struct,
	Request,
	Response,
	Selector,
	Strategy::{Capabilities, Metrics, Trait as StrategyTrait},
	Type,
};
