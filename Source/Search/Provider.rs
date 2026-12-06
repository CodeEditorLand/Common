//! # Search::Provider: the workspace-search contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can perform
//! high-performance text and file searches across the workspace.
//!
//! ## Why it exists
//!
//! Search is the one operation whose implementation is a performance decision
//! (`grep-searcher`, an index, a remote service). The contract keeps that
//! decision out of every caller.
//!
//! ## What it refuses
//!
//! - A concrete walker: the contract names the query and the options, not the
//!   engine.
//! - A reshaped result: the matches cross the wire as the DTO the caller
//!   expects.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can perform
/// high-performance text and file searches across the workspace.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Performs a text search across all workspace folders.
	///
	/// # Parameters
	/// * `QueryValue`: A DTO representing the text search query, including the
	///   pattern, case sensitivity, etc.
	/// * `OptionsValue`: A DTO representing search options, such as files to
	///   include or exclude.
	///
	/// # Returns
	/// A `Result` containing a `Value` that is a JSON array of `FileMatchDTO`s.
	async fn TextSearch(
		&self,

		QueryValue:Value,

		OptionsValue:Value,
	) -> Result<Value, Common::Enum>;
}
