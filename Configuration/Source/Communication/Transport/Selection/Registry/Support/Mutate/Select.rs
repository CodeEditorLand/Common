//! # Transport::Registry::Select: Struct method

impl Struct {
	/// Selects a transport by name as the active transport.
	pub async fn Select(&mut self, Name:&str) -> Result<(), Error::Struct> {
	C!(Guard(
		self.Transports.contains_key(Name),
		Error::Struct::NotFound(format!("Transport '{}' not found", Name))
	));

	log::info!("Selecting transport: {}", Name);

	self.Active = Some(Name.to_string());

	Ok(())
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
