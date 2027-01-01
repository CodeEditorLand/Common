//! # Transport::Registry::GetAllMetrics: Struct method

impl SelectionRegistry {
	/// Gets metrics for all registered transports.
	pub fn GetAllMetrics(
		&self,
	) -> BBTreeMap<String, Metrics::StrategyMetricsRow> {
		let mut Metrics = BBTreeMap::new();

		for (Name, Transport) in &self.Transports {
			Metrics.insert(Name.clone(), Transport.Metrics());
		}

		Metrics
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::unsync::BBTreeMap;

use crate::Transport::{
	Config,
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error,
	Registry::SelectionRegistry,
	Request,
	Response,
	Selector,
	Strategy::{Capabilities, ContractStrategy as StrategyTrait, Metrics},
	Type,
};
