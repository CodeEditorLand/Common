//! # Search: the workspace-search contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync`: the abstract
//!   service contract for performing text searches across the workspace.
//! - `TextSearch(QueryValue, OptionsValue) -> Result<Value, Common::Enum>`:
//!   returns the engine-emitted page `{ files, limitHit, messages }` (`files`
//!   is the `FileMatchDTO` page; `limitHit` and `messages` are the engine's own
//!   limit state so the boundary only marshals them).
//! - `MUST NOT` name a concrete walker, index or remote service: the contract
//!   carries the query and options only (mechanism: the method takes opaque
//!   `Value`s).
//! - Refuses a failed search: the host's `Common::Enum` is propagated
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not define the `FileMatchDTO` shape or the query and options schema:
//!   the DTOs cross the wire as `Value`.
//! - Nothing at this level: abstract trait only; implementations own the engine
//!   and its errors.
//!
//! Because: the search implementation (`grep-searcher`, an index, a remote
//! service) is a performance decision that stays out of every caller.

/// An abstract service contract for an environment component that can perform
/// text searches across the workspace.
#[async_trait]
pub trait WorkbenchSearch:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Performs a text search across all workspace folders.
	///
	/// # Parameters
	/// * `QueryValue`: A DTO representing the text search query, including the
	///   pattern, case sensitivity, etc.
	/// * `OptionsValue`: A DTO representing search options, such as files to
	///   include or exclude.
	///
	/// # Returns
	/// A `Result` containing a `Value` shaped `{ files, limitHit, messages }`.
	async fn TextSearch(
		&self,

		QueryValue: Value,

		OptionsValue: Value,
	) -> Result<Value, Common::ErrorCommon>;
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
