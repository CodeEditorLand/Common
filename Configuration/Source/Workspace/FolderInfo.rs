//! # Workspace::FolderInfo: the folder containing a URI
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that asks the `Workspace::Provider::Trait`
//! capability which open folder contains a URI, resolving to
//! `Option<(Url, String, usize)>`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `GetWorkSpaceFolderInfo` returns the provider's own
//!   error through `Common::Enum`, and `None` when the URI is outside every
//!   open folder.

use std::sync::Arc;

use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will find the workspace folder that
/// contains the given URI.
/// It uses the `Workspace::Provider::Trait` capability from the environment.
/// This is useful for determining which folder-level settings apply to a
/// specific file.
///
/// # Parameters
/// * `URIToMatch`: The `Url` of the resource (e.g., a file) for which to find
///   the containing workspace folder.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option` containing a tuple of the
/// folder's `Url`, name, and index, or `None` if the URI is not within any
/// open workspace folder.
pub fn Fn(
	URIToMatch:Url,
) -> Action::Struct<
	Arc<dyn Provider::Trait>,
	Common::Enum,
	Option<(Url, String, usize)>,
> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let URIClone = URIToMatch.clone();

		Box::pin(
			async move { Capability.GetWorkSpaceFolderInfo(URIClone).await },
		)
	}))
}
