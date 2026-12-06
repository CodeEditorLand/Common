//! # Transport::Environment: what the host can do
//!
//! The platform, its browser capabilities, and the performance and reliability
//! requirements a selection has to satisfy.
//!
//! Schema index: `Environment` declares the `Environment` relation and its
//! children.

/// Browser capability flags.
pub mod BrowserCapabilities;

/// The performance requirement.
pub mod PerformanceLevel;

/// The platform.
pub mod Platform;

/// The reliability requirement.
pub mod ReliabilityLevel;

/// The host environment.
pub mod Info;

/// What a selection is constrained by.
pub mod Constraints;

/// What a selection requires.
pub mod Requirements;
