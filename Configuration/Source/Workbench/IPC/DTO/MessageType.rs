//! # IPC::DTO::MessageType: IPC message-type data transfer objects
//!
//! ## Contract
//!
//! - Declares `MessagePriority`, the ordered priority ladder carried by IPC
//!   messages and commands.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `MessagePriority` owns the enum
//!   and its default.

/// Priority carried by an IPC message or command.
pub mod MessagePriority {
	//! # IPC::DTO::MessageType::MessagePriority: priority ladder
	//!
	//! ## Contract
	//!
	//! - `Enum`: priority ladder `Low = 0`, `Normal = 1` (default), `High = 2`,
	//!   `Critical = 3`, ordered for `<` / `>` comparisons.
	//! - `Default` yields `Normal`.
	//! - `MUST` serialize the variant names verbatim (`Low`, `Normal`, `High`,
	//!   `Critical`), matching the Mountain
	//!   `IPC::Common::MessageType::MessagePriority::Enum` wire.
	//!
	//! ## Limits
	//!
	//! - Serde encodes the variant names, not the discriminants; no queue or
	//!   scheduler applies the priority here.

	/// Priority carried by an `IPCMessage` or `IPCCommand`.
	#[derive(
		Debug,
		Clone,
		Copy,
		PartialEq,
		Eq,
		PartialOrd,
		Ord,
		Serialize,
		Deserialize,
	)]
	pub enum Enum {
		/// Lowest priority (`0`).
		Low = 0,

		/// Default priority (`1`).
		Normal = 1,

		/// Elevated priority (`2`).
		High = 2,

		/// Highest priority (`3`).
		Critical = 3,
	}

	impl Default for Enum {
		/// Defaults to `Normal`.
		fn default() -> Self { Self::Normal }
	}

	use serde::{Deserialize, Serialize};
}
