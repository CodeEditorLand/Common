//! # Transport Layer
//!
//! Defines the transport-layer abstraction that enables communication between
//! CodeEditorLand components through various mechanisms (gRPC, IPC, WASM)
//! using a unified Strategy pattern interface.
//!
//! ## Architecture
//!
//! - [`Strategy::Trait`] - Core trait all transports must implement
//! - [`Registry::TransportRegistry`] - Dynamic transport selection and
//!   management
//! - [`Request::Struct`] / [`Response::Struct`] - Common message format
//! - [`TransportError`] - Unified error taxonomy
//! - [`TransportConfig`] - Configuration structures
//!
//! ## Sub-modules
//!
//! - [`Strategy::Trait`] - Core trait all transports must implement
//! - [`TransportError`] - Unified error taxonomy
//! - [`Request`] - Common request message format
//! - [`Response`] - Common response message format
//! - [`TransportConfig`] - Configuration structures
//! - [`Common`] - Shared types and utilities
//!
//! ## Usage
//!
//! Components should use the transport abstraction to remain
//! transport-agnostic:
//!
//! ```rust
//! use CommonLibrary::Transport::{Error, Request, Strategy};
//!
//! async fn SendRequest(
//! 	Transport:&mut dyn Strategy::Trait,
//! 	Method:&str,
//! 	Payload:Vec<u8>,
//! ) -> Result<Vec<u8>, Error::Struct> {
//! 	let mut Request = Request::Struct::New(Method);
//!
//! 	Request.Payload = Payload;
//!
//! 	let Response = Transport.SendRequest(Request).await?;
//!
//! 	Ok(Response.Payload)
//! }
//! ```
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
