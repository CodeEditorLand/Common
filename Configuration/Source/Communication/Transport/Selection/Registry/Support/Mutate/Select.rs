//! # Transport::Registry::Select: Struct method

impl SelectionRegistry {
	/// Selects a transport by name as the active transport.
	pub async fn Select(
		&mut self,

		Name: &str,
	) -> Result<(), Error::MessageErrorRow> {
		C!(Guard(
			self.Transports.contains_key(Name),
			Error::MessageErrorRow::NotFound(format!(
				"Transport '{}' not found",
				Name
			))
		));

		log::info!("Selecting transport: {}", Name);

		self.Active = Some(Name.to_string());

		Ok(())
	}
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
	Strategy::{Capabilities, ContractStrategy as StrategyTrait, Metrics},
	Type,
};
