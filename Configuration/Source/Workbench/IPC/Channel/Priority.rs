//! # IPC::Channel::Priority: the scheduling lane
//!
//! ## Contract
//!
//! - `ChannelPriorityEnum` names the lanes `High`, `Normal` and `Low`.
//! - `MUST NOT` couple to `Echo::Task::Priority`: this enum stays
//!   dependency-free on Echo (mechanism: separate enum).
//!
//! ## Limits
//!
//! - Does not order lanes numerically; Mountain's `mountain_ipc_invoke` wrapper
//!   maps `ChannelPriorityEnum` to `Echo::Task::Priority` at the single submit
//!   site.

/// The scheduling lanes, isolated from `Echo::Task::Priority` so Common
/// stays dependency-free on Echo.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ChannelPriorityEnum {
	/// Direct user action.
	High,

	/// Everything not classified as `High` or `Low`.
	Normal,

	/// Background or deferrable work.
	Low,
}

/// Echo scheduler lane for a channel.
#[path = "Priority/Priority.rs"]
mod Priority;
