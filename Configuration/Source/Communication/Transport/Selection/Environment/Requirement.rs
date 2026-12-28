//! # Transport::Environment::Requirement: what a selection requires
//!
//! ## Contract
//!
//! - `Struct` carries `StreamingRequired`, `CrossProcess`, `CrossNetwork`,
//!   `Performance`, `Reliability` and optional `MaximumLatencyMilliseconds`.
//! - `Default` sets the flags to `false`, both levels to `Medium` and the
//!   latency limit to `None`.
//!
//! ## Limits
//!
//! - Does not enforce the requirements; the selection strategy owns
//!   enforcement.

/// Requirements a transport selection must satisfy.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Whether bidirectional streaming is required
	pub StreamingRequired:bool,

	/// Whether cross-process communication is needed
	pub CrossProcess:bool,

	/// Whether cross-network communication is needed
	pub CrossNetwork:bool,

	/// Performance requirement level
	pub Performance:PerformanceLevel::Enum,

	/// Reliability requirement level
	pub Reliability:ReliabilityLevel::Enum,

	/// Maximum acceptable latency in milliseconds (optional)
	pub MaximumLatencyMilliseconds:Option<u64>,
}

mod ImplDefault;

use crate::Transport::Environment::{PerformanceLevel, ReliabilityLevel};
