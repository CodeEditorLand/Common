//! # Testing::DTO::Run::TestResult: One per-test outcome record

/// One per-test outcome record.
///
/// Mirrors the Mountain `Environment::TestProvider::TestResult::RunTestResult`
/// payload; the wire keys stay PascalCase, so this struct deliberately omits
/// `rename_all = "camelCase"`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct RunTestResult {
	/// Unique identifier for this test within its controller.
	pub TestIdentifier: String,

	/// Fully-qualified human-readable test name.
	pub FullName: String,

	/// Execution status.
	pub Status: super::super::Item::TestResultState::ItemTestResultState,

	/// Execution duration in milliseconds, if measured.
	pub DurationMs: Option<u64>,

	/// Error message string, populated on failure.
	pub ErrorMessage: Option<String>,

	/// Stack trace string, populated on failure.
	pub StackTrace: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
