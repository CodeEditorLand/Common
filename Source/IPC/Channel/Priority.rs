//! # IPC::Channel::Priority: the scheduling lane
//!
//! Exports: `Enum`.

/// Deliberately isolated from `Echo::Task::Priority` so Common stays
/// dependency-free on Echo. Mountain's `mountain_ipc_invoke` wrapper maps
/// `Enum` → `Echo::Task::Priority` at the single submit site.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Enum {
	High,

	Normal,

	Low,
}

