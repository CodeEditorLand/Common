//! # ProvideSignatureHelp Effect
//!
//! Defines the `Action::Struct` for requesting signature help from a language
//! feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::Position::Struct,
	Registry,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request signature help.
pub fn Fn(
	DocumentURI:Url,

	Position::Struct:Position::Struct,

	ContextDTO:Value,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Value>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let DocumentURIClone = DocumentURI.clone();

			let ContextDTOClone = ContextDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideSignatureHelp(
						DocumentURIClone,
						Position::Struct,
						ContextDTOClone,
					)
					.await
			})
		},
	))
}
