//! # Synchronization Service
//!
//! ## What this is
//!
//! The module interface for the User Data Synchronization service contract,
//! which syncs settings, snippets, UI state and other user data across
//! application instances; it declares the `Synchronization` namespace and its
//! `Provider` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file;
//!   `Synchronization::Provider` owns the sync contract and its refusals.
//! Schema index: `Synchronization` declares the `Synchronization` namespace and
//! its children.

/// Trait for synchronizing user data across application instances.
pub mod Provider;
