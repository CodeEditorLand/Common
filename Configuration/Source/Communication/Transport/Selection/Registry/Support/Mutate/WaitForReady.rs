//! # Transport::Registry::WaitForReady: Struct method

impl Struct {

	/// Waits for a transport to be ready (connected) with timeout.
	pub async fn WaitForReady(
		&self,

		Name:&str,

		Timeout:Duration,
	) -> Result<(), Error::Struct> {
		let Start = Instant::now();

		let Transport = self.Get(Name).ok_or_else(|| {
			Error::Struct::NotFound(format!("Transport '{}' not found", Name))
		})?;

		use tokio::time::Instant;

		loop {
			if Transport.IsConnected() {
				return Ok(());
			}

			if Start.elapsed() >= Timeout {
				return Err(Error::Struct::Timeout(
					"Transport did not become ready within timeout",
				));
			}

			tokio::time::sleep(Duration::from_millis(50)).await;
		}
	}
}

use std::{collections::HashMap, sync::Arc, time::Duration};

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
