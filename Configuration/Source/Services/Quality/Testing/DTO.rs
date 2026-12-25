//! # Testing::DTO: test-controller and test-result data transfer objects
//!
//! ## Contract
//!
//! - `Item::TestRunProfileKind::Enum`, `Item::TestResultState::Enum`: fixed
//!   discriminant enums mirroring VS Code's test enums.
//! - `Item::TestItem::Struct`, `Item::TestRunRequest::Struct`,
//!   `Item::TestMessage::Struct`, `Item::TestMessageStackFrame::Struct` and
//!   `Item::TestCoverageCount::Struct`: serializable shapes for the `tests`
//!   namespace, fields serialised `camelCase`.
//! - `Run::TestRun::Struct`: one running or finished test run.
//! - `Run::TestResult::Struct`: one per-test outcome record (`TestIdentifier`,
//!   `FullName`, `Status`, optional `DurationMs`, `ErrorMessage` and
//!   `StackTrace`). Its wire keys are PascalCase (no `rename_all`), matching
//!   the Mountain `Environment::TestProvider::Run::TestResult::Struct::Struct`
//!   payload; `Status` is `Item::TestResultState::Enum`.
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

/// test item, profile, message and coverage DTOs
pub mod Item;

/// test run and result DTOs
pub mod Run;
