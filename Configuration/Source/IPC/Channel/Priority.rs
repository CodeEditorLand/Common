//! # IPC::Channel::Priority: the scheduling lane
//!
//! ## What this is
//!
//! The IPC scheduling priority enum (`High`, `Normal`, `Low`), kept separate
//! from `Echo::Task::Priority` so Common stays dependency-free on Echo.
//! Mountain's `mountain_ipc_invoke` wrapper maps it at the single submit site.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is an enum with three named lanes; there is no
//!   numeric ordering to misuse.

/// Deliberately isolated from `Echo::Task::Priority` so Common stays
/// dependency-free on Echo. Mountain's `mountain_ipc_invoke` wrapper maps
/// `Enum` → `Echo::Task::Priority` at the single submit site.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Enum {
	High,

	Normal,

	Low,
}
