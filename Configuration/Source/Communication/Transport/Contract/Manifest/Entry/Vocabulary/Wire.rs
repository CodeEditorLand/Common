//! # Transport::Manifest::Entry::Vocabulary::Wire: the concrete carrier a manifest row can use

/// The concrete carrier a manifest row can use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Enum {
	/// Native gRPC over HTTP/2 (Node, Server, Cocoon, Worker).
	GrpcNative,

	/// gRPC-Web/Connect over HTTP (browser, Tauri WebView).
	GrpcWeb,

	/// Tauri IPC command invocation.
	TauriIPC,

	/// Tauri binary channel framing.
	TauriChannel,

	/// Tauri event bridge (`sky://` events).
	TauriEvents,

	/// WebSocket transport.
	WebSocket,

	/// Electron IPC.
	ElectronIPC,

	/// No carrier; the row is declaration-only.
	None,
}

/// The wire's declared spelling.
mod AsStr;

/// The existing transport family this wire belongs to.
mod Type;

/// Whether this is a gRPC wire.
mod IsGrpc;

/// Whether this is a Tauri wire.
mod IsTauri;

/// Whether a concrete carrier is named.
mod IsConcrete;

/// `Display` uses the wire's declared spelling.
mod ImplDisplay;

/// `FromStr` parses the wire's declared spelling.
mod ImplFromStr;

use serde::{Deserialize, Serialize};
