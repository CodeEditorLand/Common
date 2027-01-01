//! # Transport::Type: which mechanism carries the message
//!
//! ## Contract
//!
//! - `TransportMessageEnum` names the transport mechanism: `gRPC`, `IPC`,
//!   `WASM` or `Unknown`.
//! - `AsString() -> &'static str` returns `"gRPC"`, `"IPC"`, `"WASM"` or
//!   `"unknown"`; `Display` writes the same string.
//! - `FromStr::from_str` accepts those spellings case-insensitively and refuses
//!   an unrecognised spelling with an `anyhow::Error` naming the input
//!   (mechanism: `match` + `Err`).
//! - Declares `Default`, `Detector` and `Test`.
//!
//! ## Limits
//!
//! - `FromStr` rejects leading/trailing whitespace; the serde derive uses the
//!   variant names, not `AsString`.

/// Transport type enumeration.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Hash,
	Serialize,
	Deserialize,
)]
pub enum TransportMessageEnum {
	/// gRPC over HTTP/2
	gRPC,

	/// Native inter-process communication (Unix sockets, named pipes)
	IPC,

	/// WebAssembly/WebWorker transport (browser)
	WASM,

	/// Unknown or unspecified transport
	Unknown,
}

mod AsString;

mod ImplDisplay;

mod ImplFromStr;

/// The default environment detector.
pub mod Default;

/// The detector contract.
pub mod Detector;

/// Enum round-trip and detector tests.
#[cfg(test)]
pub mod Test;

use std::fmt;

use serde::{Deserialize, Serialize};
