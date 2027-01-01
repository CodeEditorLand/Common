//! # Transport::Registry::Unregister: Struct method

impl SelectionRegistry {
	/// Unregisters a transport from the registry.
	///
	/// Removing the active transport clears the active name: a removed instance
	/// must not stay selected by name.
	pub async fn Unregister(
		&mut self,

		Name: &str,
	) -> Result<(), Error::MessageErrorRow> {
		let TransportOption = self.Transports.remove(Name);

		match TransportOption {
			Some(_Transport) => {
				// Arc<dyn StrategyTrait> does not expose mutable
				// disconnect here; callers should disconnect before
				// unregistering if needed.
				if self.Active.as_deref() == Some(Name) {
					self.Active = None;
				}

				log::info!("Unregistered transport: {}", Name);

				Ok(())
			},

			None => {
				Err(Error::MessageErrorRow::NotFound(format!(
					"Transport '{}' not found",
					Name
				)))
			},
		}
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
