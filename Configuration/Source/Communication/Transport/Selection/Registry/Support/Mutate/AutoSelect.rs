//! # Transport::Registry::AutoSelect: Struct method

impl Struct {

	/// Automatically selects the best transport based on the provided context.
	///
	/// The selector returns a transport *kind* (`"IPC"`, `"gRPC"`). A registry
	/// may hold instances under arbitrary names, so the kind is resolved to an
	/// actual registered instance: the name itself when it matches, otherwise
	/// the lexicographically first instance whose `TransportKind` matches. The
	/// order is stable, so equal candidates always select the same instance.
	pub async fn AutoSelect(
		&mut self,

		Context:&Context::Struct,
	) -> Result<String, Error::Struct> {
		let SelectedKind = self.Selector.SelectBest(Context)?;

		let SelectedName = match self.Transports.contains_key(&SelectedKind) {
			true => SelectedKind,

			false => {
				let mut Candidates:Vec<&String> = self
					.Transports
					.iter()
					.filter(|(_, Transport)| {
						Transport.TransportKind().AsString() == SelectedKind
					})
					.map(|(Name, _)| Name)
					.collect();

				Candidates.sort();

				match Candidates.first() {
					Some(Name) => (*Name).clone(),

					None => {
						return Err(Error::Struct::NotFound(format!(
							"No registered transport of kind '{}'",

							SelectedKind
						)));
					},
				}
			},
		};

		self.Select(&SelectedName).await?;

		Ok(SelectedName)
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
