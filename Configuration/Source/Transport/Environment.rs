//! # Transport::Environment: what the host can do
//!
//! ## What this is
//!
//! The module interface for the transport host environment: platform, browser
//! capabilities, performance and reliability requirements, and the
//! constraints/requirements a transport selection must satisfy; it declares
//! the `Environment` relation and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file;
//!   `Environment::Constraints` and `Environment::Requirements` own selection
//!   checks.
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
