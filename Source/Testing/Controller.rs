//! # Testing::Controller: the test-controller contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can manage
//! test providers and test runs contributed by extensions, mirroring the
//! `vscode.test` API.
//!
//! ## Why it exists
//!
//! Extensions contribute test controllers; the host runs them. One contract
//! names both halves so a caller never reaches into the extension host.
//!
//! ## What it refuses
//!
//! - A concrete host: the contract is generic over the environment.
//! - A renamed request: the run request crosses the wire as the DTO the
//!   extension produced.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can manage
/// test providers and test runs contributed by extensions.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Registers a new test controller from a sidecar (extension host).
	///
	/// # Parameters
	/// * `ControllerID`: A unique identifier for the test controller.
	/// * `Label`: A human-readable label for the test controller.
	async fn RegisterTestController(
		&self,

		ControllerID:String,

		Label:String,
	) -> Result<(), Common::Enum>;

	/// Runs a set of tests.
	///
	/// # Parameters
	/// * `ControllerID`: The ID of the controller that owns the tests to be
	///   run.
	/// * `TestRunRequest`: A DTO representing the request, including which
	///   specific tests to run (or all if omitted) and whether it's a debug
	///   run.
	async fn RunTests(
		&self,

		ControllerID:String,

		TestRunRequest:Value,
	) -> Result<(), Common::Enum>;
}
