//! # Workspace::FoldersInfo: every open workspace folder
//!
//! Defines the `Action::Struct` for retrieving information about all open
//! workspace folders.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use url::Url;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will retrieve information about all
/// currently open workspace folders.
/// It uses the `Workspace::Provider::Trait` capability from the environment to perform
/// the operation.
///
/// # Returns
/// An `Action::Struct` that resolves with a `Vec` of tuples, where each tuple
/// contains the folder's `Url`, its name as a `String`, and its zero-based
/// index.
pub fn Fn() -> Action::Struct<
	Arc<dyn Provider::Trait>,
	Common::Enum,
	Vec<(Url, String, usize)>,
> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		Box::pin(async move { Capability.GetWorkspaceFoldersInfo().await })
	}))
}
