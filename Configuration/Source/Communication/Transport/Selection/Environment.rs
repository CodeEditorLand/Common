//! # Transport::Environment: what the host can do
//!
//! ## Contract
//!
//! - Declares the host-environment children: `BrowserCapabilities`,
//!   `PerformanceLevel`, `Platform`, `ReliabilityLevel`, `Info`, `Constraints`
//!   and `Requirement`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Environment::Constraints` and
//!   `Environment::Requirement` own selection checks.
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
pub mod Requirement;
