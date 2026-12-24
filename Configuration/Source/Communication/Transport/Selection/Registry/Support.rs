//! # Transport::Registry::Support: private registry method groups
//!
//! ## Contract
//!
//! - Declares the private `Access`, `Construct` and `Mutate` categories that
//!   hold the registry's query, construction and registration methods.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub(super) mod Access;

pub(super) mod Construct;

pub(super) mod Mutate;
