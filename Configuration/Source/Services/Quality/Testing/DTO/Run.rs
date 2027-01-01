//! # Testing::DTO::Run: test run and result DTOs

/// One test run.
pub mod TestRun;

/// One per-test outcome record.
///
/// Mirrors the Mountain `Environment::TestProvider::TestResult::RunTestResult`
/// payload; the wire keys stay PascalCase, so this struct deliberately omits
/// `rename_all = "camelCase"`.
pub mod TestResult;
