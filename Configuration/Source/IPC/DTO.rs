//! # IPC DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects of the Inter-Process
//! Communication service; it declares the `DTO` namespace and its `Target`
//! child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DTO::Target` owns the
//!   target enum and its refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// Enum identifying the target service context for an RPC message.
pub mod Target;
