//! # Tasks::DTO: task data transfer objects
//!
//! ## Contract
//!
//! - `Option::TaskScope::OptionTaskScope`,
//!   `Option::TaskRevealKind::OptionTaskRevealKind`,
//!   `Option::TaskPanelKind::OptionTaskPanelKind` and
//!   `Option::TaskRunOn::OptionTaskRunOn`: fixed discriminant enums mirroring
//!   VS Code's `Option::TaskScope::OptionTaskScope`,
//!   `Option::TaskRevealKind::OptionTaskRevealKind`,
//!   `Option::TaskPanelKind::OptionTaskPanelKind` and
//!   `Option::TaskRunOn::OptionTaskRunOn`.
//! - `Execution::Task::ExecutionTaskRow`,
//!   `Execution::TaskExecution::ExecutionTaskExecution` and
//!   `Option::TaskPresentationOptions::OptionTaskPresentationOptions`:
//!   serializable shapes for the `tasks` namespace, fields serialised
//!   `camelCase`.
//! - `Execution::TaskProcess::ExecutionTaskProcess`: the process descriptor
//!   carried by task-process events.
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
