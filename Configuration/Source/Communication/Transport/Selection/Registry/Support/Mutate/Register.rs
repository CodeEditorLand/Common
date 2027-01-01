//! # Transport::Registry::Register: Struct method

impl SelectionRegistry {
	/// Registers a new transport with the registry.
	///
	/// Registering the same instance under the same name again is idempotent: a
	/// repeated module-level registration must not fail. A different instance
	/// under a name that is already taken is a conflict, not a silent
	/// replacement of a transport that may still own a connection.
	pub fn Register(
		&mut self,

		Name: String,

		Transport: Arc<dyn StrategyTrait>,
	) -> Result<(), Error::MessageErrorRow> {
		if Name.trim().is_empty() {
			return Err(Error::MessageErrorRow::InvalidRequest(
				"Transport name must not be empty".to_string(),
			));
		}

		match self.Transports.get(&Name) {
			Some(Existing) => {
				if Arc::ptr_eq(Existing, &Transport) {
					return Ok(());
				}

				return Err(Error::MessageErrorRow::InvalidRequest(format!(
					"Transport '{}' is already registered with a different \
				 instance",
					Name
				)));
			},

			None => {},
		}

		log::info!("Registering transport: {}", Name);

		self.Transports.insert(Name, Transport);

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
