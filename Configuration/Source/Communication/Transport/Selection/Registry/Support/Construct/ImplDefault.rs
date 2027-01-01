//! # Transport::Registry::Default: Struct implementation

impl Default for SelectionRegistry {

	fn default() -> Self { Self::New() }
}

use std::{sync::Arc, time::Duration};

use crate::Transport::{
	Config,
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error,
	Registry::SelectionRegistry,
	Request,
	Response,
	Selector,
	Strategy::{Capabilities, Metrics, ContractStrategy as StrategyTrait},
	Type,
};
