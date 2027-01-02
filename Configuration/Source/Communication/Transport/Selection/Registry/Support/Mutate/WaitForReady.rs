//! # Transport::Registry::WaitForReady: Struct method

impl SelectionRegistry {
	/// Waits for a transport to be ready (connected) with timeout.
	pub async fn WaitForReady(
		&self,

		Name: &str,

		Timeout: Duration,
	) -> Result<(), Error::MessageErrorRow> {
		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		let Start = Clock.Uptime();

		let Transport = self.Get(Name).ok_or_else(|| {
			Error::MessageErrorRow::NotFound(format!(
				"Transport '{}' not found",
				Name
			))
		})?;

		loop {
			if Transport.IsConnected() {
				return Ok(());
			}

			if Clock.Uptime().saturating_sub(Start) >= Timeout {
				return Err(Error::MessageErrorRow::Timeout(
					"Transport did not become ready within timeout",
				));
			}

			tokio::time::sleep(Duration::from_millis(50)).await;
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
