//! # Testing: the test-controller contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares
//!   `RegisterTestController(ControllerID, Label)` and `RunTests(ControllerID,
//!   TestRunRequest)`.
//! - `RegisterTestFollowupProvider`, `CreateTestRun`, `EndTestRun`,
//!   `PublishTestResults` and `UpdateTestItems` are provided methods that
//!   default to `Common::Enum::NotImplemented` so an implementation that does
//!   not wire the test-run surface still satisfies the contract;
//!   `GetTestResults` defaults to an honest `NotImplemented` refusal.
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

/// Data transfer objects for the test surface.
pub mod DTO;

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

	/// Registers a test follow-up provider.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire follow-up providers.
	async fn RegisterTestFollowupProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Testing::RegisterTestFollowupProvider".to_string(),
		})
	}

	/// Creates a test run for `ControllerID` and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test runs.
	async fn CreateTestRun(
		&self,

		ControllerID:String,

		Request:Value,
	) -> Result<u32, Common::Enum> {
		let _ = (ControllerID, Request);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Testing::CreateTestRun".to_string(),
		})
	}

	/// Ends the test run identified by `RunID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test runs.
	async fn EndTestRun(&self, RunID:u32) -> Result<(), Common::Enum> {
		let _ = RunID;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Testing::EndTestRun".to_string(),
		})
	}

	/// Publishes results for the test run identified by `RunID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test runs.
	async fn PublishTestResults(
		&self,

		RunID:u32,

		Results:Vec<Value>,
	) -> Result<(), Common::Enum> {
		let _ = (RunID, Results);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Testing::PublishTestResults".to_string(),
		})
	}

	/// Updates the test items reported by `ControllerID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test item updates.
	async fn UpdateTestItems(
		&self,

		ControllerID:String,

		Items:Vec<Value>,
	) -> Result<(), Common::Enum> {
		let _ = (ControllerID, Items);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Testing::UpdateTestItems".to_string(),
		})
	}

	/// Returns the current test results.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not expose test results.
	async fn GetTestResults(&self) -> Result<Value, Common::Enum> {
		Err(Common::Enum::NotImplemented {
			FeatureName:"Testing::GetTestResults".to_string(),
		})
	}
}
