//! # Testing::DTO: test-controller and test-result data transfer objects
//!
//! ## Contract
//!
//! - `TestRunProfileKind`, `TestResultState`: fixed discriminant enums
//!   mirroring VS Code's test enums.
//! - `TestItem`, `TestRunRequest`, `TestMessage`, `TestMessageStackFrame` and
//!   `TestCoverageCount`: serializable shapes for the `tests` namespace, fields
//!   serialised `camelCase`.
//! - `TestRun`: one running or finished test run.
//! - `TestResult`: one per-test outcome record (`TestIdentifier`, `FullName`,
//!   `Status`, optional `DurationMs`, `ErrorMessage` and `StackTrace`). Its
//!   wire keys are PascalCase (no `rename_all`), matching the Mountain
//!   `Environment::TestProvider::TestResult::Struct` payload; `Status` is
//!   `TestResultState`.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate test item hierarchy or coverage data: the controller
//!   owns both.
//! - Does not model test events; they cross the Sky event channel.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The kind of a test-run profile.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TestRunProfileKind {
	/// A run profile.
	Run = 1,

	/// A debug profile.
	Debug = 2,

	/// A coverage profile.
	Coverage = 3,
}

/// The state of one test result.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TestResultState {
	/// The test is queued.
	Queued = 0,

	/// The test is running.
	Running = 1,

	/// The test passed.
	Passed = 2,

	/// The test failed.
	Failed = 3,

	/// The test was skipped.
	Skipped = 4,

	/// The test errored.
	Errored = 5,
}

/// One test item in the test tree.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TestItem {
	/// The item's identifier.
	pub ID:String,

	/// The item's display label.
	pub Label:String,

	/// The item's URI, when it maps to a resource.
	pub URI:Option<String>,

	/// The item's children.
	pub Children:Vec<TestItem>,

	/// The item's optional description.
	pub Description:Option<String>,

	/// The item's optional sort text.
	pub SortText:Option<String>,

	/// The item's optional range.
	pub Range:Option<Value>,

	/// The item's optional error.
	pub Error:Option<String>,
}

/// One test-run request.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TestRunRequest {
	/// The specific items to run, or `None` for all items.
	pub Include:Option<Vec<String>>,

	/// The items to exclude.
	pub Exclude:Vec<String>,

	/// Whether this is a debug run.
	pub IsDebug:bool,
}

/// One test message.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TestMessage {
	/// The message text.
	pub Message:String,

	/// The message's severity.
	pub Severity:Option<u8>,

	/// The stack frames associated with the message.
	pub StackTrace:Vec<TestMessageStackFrame>,
}

/// One stack frame in a test message.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TestMessageStackFrame {
	/// The frame's label.
	pub Label:String,

	/// The frame's URI.
	pub URI:Option<String>,

	/// The frame's position.
	pub Position:Option<Value>,
}

/// A test coverage count.
#[derive(
	Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq,
)]
#[serde(rename_all = "camelCase")]
pub struct TestCoverageCount {
	/// The covered count.
	pub Covered:u32,

	/// The total count.
	pub Total:u32,
}

/// One test run.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TestRun {
	/// The run's host-assigned identifier.
	pub ID:u32,

	/// The controller that owns the run.
	pub ControllerID:String,

	/// The run's display name.
	pub Name:Option<String>,

	/// Whether this is a debug run.
	pub IsDebug:bool,

	/// Whether the run has completed.
	pub Completed:bool,
}

/// One per-test outcome record.
///
/// Mirrors the Mountain `Environment::TestProvider::TestResult::Struct`
/// payload; the wire keys stay PascalCase, so this struct deliberately omits
/// `rename_all = "camelCase"`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct TestResult {
	/// Unique identifier for this test within its controller.
	pub TestIdentifier:String,

	/// Fully-qualified human-readable test name.
	pub FullName:String,

	/// Execution status.
	pub Status:TestResultState,

	/// Execution duration in milliseconds, if measured.
	pub DurationMs:Option<u64>,

	/// Error message string, populated on failure.
	pub ErrorMessage:Option<String>,

	/// Stack trace string, populated on failure.
	pub StackTrace:Option<String>,
}
