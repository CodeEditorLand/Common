//! # Tasks::DTO: task data transfer objects
//!
//! ## Contract
//!
//! - `Option::TaskScope::Enum`, `Option::TaskRevealKind::Enum`,
//!   `Option::TaskPanelKind::Enum` and `Option::TaskRunOn::Enum`: fixed
//!   discriminant enums mirroring VS Code's `Option::TaskScope::Enum`,
//!   `Option::TaskRevealKind::Enum`, `Option::TaskPanelKind::Enum` and
//!   `Option::TaskRunOn::Enum`.
//! - `Execution::Task::Struct`, `Execution::TaskExecution::Struct` and
//!   `Option::TaskPresentationOptions::Struct`: serializable shapes for the
//!   `tasks` namespace, fields serialised `camelCase`.
//! - `Execution::TaskProcess::Struct`: the process descriptor carried by
//!   task-process events.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate `Definition` or `Execution`: they stay opaque `Value`s
//!   because each task type has its own definition shape.
//! - Does not model task events; they cross the Sky event channel.

/// task scope, reveal, panel, run-on and presentation DTOs
pub mod Option;

/// task, task-execution and task-process DTOs
pub mod Execution;
