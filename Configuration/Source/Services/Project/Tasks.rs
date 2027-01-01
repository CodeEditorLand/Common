//! # Tasks: the task-provider and task-execution contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   `tasks` namespace surface: `RegisterTaskProvider`,
//!   `UnregisterTaskProvider`, `FetchTasks`, `ExecuteTask`, `TerminateTask` and
//!   `GetTaskExecutions`.
//! - `GetTaskExecution` and the `OnDidStartTask`, `OnDidEndTask`,
//!   `OnDidStartTaskProcess` and `OnDidEndTaskProcess` subscriptions are
//!   provided methods with honest `Ok(None)`/`NotImplemented` defaults.
//! - `MUST` return `Ok(None)` or an empty list for an absent task type or
//!   execution and `Err(Common::Enum)` only for a host failure (mechanism:
//!   `Result`).
//! - `MUST` identify a running task by the execution identifier the host
//!   returned from `ExecuteTask` (mechanism: `TerminateTask` takes that
//!   identifier).
//! - Refuses a failed task operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The Tasks capability is owned by the stock VS Code TypeScript/Node task
//!   service through the Cocoon extension host (`TierGate::External`); Mountain
//!   keeps no native `TasksProvider` implementation. The defaults above remain
//!   the contract for an environment without a task service.
//! - Does not resolve `package.json` task definitions or run problem matchers:
//!   the host owns task discovery and execution.
//! - Does not deliver event payloads itself: the `OnDid*` subscriptions record
//!   a listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel and Cocoon notifications.
//! - Does not define the task execution payload in full: the DTO carries the
//!   opaque definition and execution fields as `Value`.

/// Data transfer objects for the task surface.
pub mod DTO;

/// The `tasks` namespace contract for an environment component: task-provider
/// registration, task discovery and task execution.
#[async_trait]
pub trait ProjectTasks: Environment::RuntimeEnvironment + Send + Sync {
	/// Registers a task provider for `TaskType`.
	async fn RegisterTaskProvider(
		&self,

		TaskType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Removes the task provider registered for `TaskType`.
	async fn UnregisterTaskProvider(
		&self,

		TaskType: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Fetches tasks from the registered providers, optionally filtered by
	/// task type.
	async fn FetchTasks(
		&self,

		TaskType: Option<String>,
	) -> Result<Vec<Value>, Common::ErrorCommon>;

	/// Executes a task and returns a
	/// `DTO::Execution::TaskExecution::ExecutionTaskExecution` value.
	async fn ExecuteTask(
		&self,

		Task: Value,
	) -> Result<Value, Common::ErrorCommon>;

	/// Terminates the running task identified by `TaskExecutionID`.
	async fn TerminateTask(
		&self,

		TaskExecutionID: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns every currently running task execution.
	async fn GetTaskExecutions(
		&self,
	) -> Result<Vec<Value>, Common::ErrorCommon>;

	/// Returns the task execution identified by `TaskExecutionID`, or `None`.
	async fn GetTaskExecution(
		&self,

		TaskExecutionID: String,
	) -> Result<
		Option<DTO::Execution::TaskExecution::ExecutionTaskExecution>,
		Common::ErrorCommon,
	> {
		let _ = TaskExecutionID;

		Ok(None)
	}

	/// Subscribes to `tasks.onDidStartTask` for `ListenerHandle`.
	async fn OnDidStartTask(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Tasks::OnDidStartTask".to_string(),
		})
	}

	/// Subscribes to `tasks.onDidEndTask` for `ListenerHandle`.
	async fn OnDidEndTask(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Tasks::OnDidEndTask".to_string(),
		})
	}

	/// Subscribes to `tasks.onDidStartTaskProcess` for `ListenerHandle`.
	async fn OnDidStartTaskProcess(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Tasks::OnDidStartTaskProcess".to_string(),
		})
	}

	/// Subscribes to `tasks.onDidEndTaskProcess` for `ListenerHandle`.
	async fn OnDidEndTaskProcess(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Tasks::OnDidEndTaskProcess".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
