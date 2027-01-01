//! # Testing: the test-controller contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `RegisterTestController(ControllerID, Label)` and `RunTests(ControllerID,
//!   TestRunRequest)`.
//! - `RegisterTestFollowupProvider`, `CreateTestRun`, `EndTestRun`,
//!   `PublishTestResults` and `UpdateTestItems` are provided methods that
//!   default to `Common::Enum::NotImplemented` so an implementation that does
//!   not wire the test-run surface still satisfies the contract;
//!   `GetTestResults` defaults to an honest `NotImplemented` refusal.
//! - `GetTestItems`, `RefreshTestController`, `GetTestRuns`,
//!   `OnDidChangeTestItems`, `OnDidCreateTestRun`, `OnDidEndTestRun` and
//!   `OnDidChangeTestResults` are provided methods with honest empty defaults
//!   or `Common::Enum::NotImplemented`.
//! - `MUST` return `Common::Enum` on failure from both operations (mechanism:
//!   `Result<_, Common::Enum>`).
//!
//! ## Limits
//!
//! - Mountain's `Environment::TestProvider` overrides the test follow-up,
//!   test-run, test-result, test-item, refresh and `OnDid*` defaults over the
//!   MainThread testing registries; the defaults above remain the contract for
//!   an environment without that provider.
//! - Does not define the `TestRunRequest` DTO: it crosses the wire as a JSON
//!   `Value` produced by the extension.
//! - Does not name a concrete host: the contract is generic over the
//!   environment.
//! - Does not deliver event payloads itself: the `OnDid*` subscriptions record
//!   a listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel.
//!
//! Because: extensions contribute test controllers and the host runs them; one
//! contract names both halves so a caller never reaches into the extension
//! host.

/// Data transfer objects for the test surface.
pub mod DTO;

/// An abstract service contract for an environment component that can manage
/// test providers and test runs contributed by extensions.
#[async_trait]
pub trait QualityTesting:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Registers a new test controller from a sidecar (extension host).
	///
	/// # Parameters
	/// * `ControllerID`: A unique identifier for the test controller.
	/// * `Label`: A human-readable label for the test controller.
	async fn RegisterTestController(
		&self,

		ControllerID: String,

		Label: String,
	) -> Result<(), Common::ErrorCommon>;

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

		ControllerID: String,

		TestRunRequest: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers a test follow-up provider.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire follow-up providers.
	async fn RegisterTestFollowupProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::RegisterTestFollowupProvider".to_string(),
		})
	}

	/// Creates a test run for `ControllerID` and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test runs.
	async fn CreateTestRun(
		&self,

		ControllerID: String,

		Request: Value,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = (ControllerID, Request);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::CreateTestRun".to_string(),
		})
	}

	/// Ends the test run identified by `RunID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test runs.
	async fn EndTestRun(&self, RunID: u32) -> Result<(), Common::ErrorCommon> {
		let _ = RunID;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::EndTestRun".to_string(),
		})
	}

	/// Publishes results for the test run identified by `RunID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test runs.
	async fn PublishTestResults(
		&self,

		RunID: u32,

		Results: Vec<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (RunID, Results);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::PublishTestResults".to_string(),
		})
	}

	/// Updates the test items reported by `ControllerID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test item updates.
	async fn UpdateTestItems(
		&self,

		ControllerID: String,

		Items: Vec<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ControllerID, Items);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::UpdateTestItems".to_string(),
		})
	}

	/// Returns the current test results.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not expose test results.
	async fn GetTestResults(&self) -> Result<Value, Common::ErrorCommon> {
		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::GetTestResults".to_string(),
		})
	}

	/// Returns every test item reported by `ControllerID`.
	async fn GetTestItems(
		&self,

		ControllerID: String,
	) -> Result<Vec<DTO::Item::TestItem::ItemTestItem>, Common::ErrorCommon>
	{
		let _ = ControllerID;

		Ok(Vec::new())
	}

	/// Asks `ControllerID` to refresh its test items.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire test-item refresh.
	async fn RefreshTestController(
		&self,

		ControllerID: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ControllerID;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::RefreshTestController".to_string(),
		})
	}

	/// Returns every known test run.
	async fn GetTestRuns(
		&self,
	) -> Result<Vec<DTO::Run::TestRun::RunTestRun>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Subscribes to test-item changes for `ListenerHandle`.
	async fn OnDidChangeTestItems(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::OnDidChangeTestItems".to_string(),
		})
	}

	/// Subscribes to test-run creation for `ListenerHandle`.
	async fn OnDidCreateTestRun(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::OnDidCreateTestRun".to_string(),
		})
	}

	/// Subscribes to test-run completion for `ListenerHandle`.
	async fn OnDidEndTestRun(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::OnDidEndTestRun".to_string(),
		})
	}

	/// Subscribes to test-result changes for `ListenerHandle`.
	async fn OnDidChangeTestResults(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Testing::OnDidChangeTestResults".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
