//! # Transport Layer
//!
//! ## What this is
//!
//! The transport-layer abstraction enabling communication between components
//! over gRPC, IPC or WASM behind one Strategy interface: the `Strategy::Trait`,
//! request/response/error types, configuration, context, selector, environment,
//! type detection and registry.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a module map; each child owns its contract
//!   and refusals.
//! Schema index: `Transport` declares the `Transport` namespace and its
//! children.

// --- Core Trait and Types ---
pub mod Correlation;

pub mod Timestamp;

pub mod Strategy;

/// Circuit breaker: fault tolerance for one transport.
pub mod CircuitBreaker;

/// Retry strategy and its timings.
pub mod Retry;

pub mod Error;

pub mod Request;

pub mod Response;

pub mod Config;

/// What the host can do, and what a selection requires.
pub mod Context;

/// How a transport is chosen from the registered ones.
pub mod Selector;

/// What the host can do, and what a selection requires.
pub mod Environment;

/// Which mechanism carries the message, and how it is detected.
pub mod Type;

pub mod Registry;
