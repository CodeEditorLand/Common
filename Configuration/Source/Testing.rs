//! # Testing: the test-controller contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares
//!   `RegisterTestController(ControllerID, Label)` and `RunTests(ControllerID,
//!   TestRunRequest)`.
//! - `MUST` return `Common::Enum` on failure from both operations (mechanism:
//!   `Result<_, Common::Enum>`).
//!
//! ## Limits
//!
//! - Does not define the `TestRunRequest` DTO: it crosses the wire as a JSON
//!   `Value` produced by the extension.
//! - Does not name a concrete host: the contract is generic over the
//!   environment.
//!
//! Because: extensions contribute test controllers and the host runs them; one
//! contract names both halves so a caller never reaches into the extension
//! host.

use async_trait::async_trait;

use serde_json::Value;

use crate::{Environment, Error::Common};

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
