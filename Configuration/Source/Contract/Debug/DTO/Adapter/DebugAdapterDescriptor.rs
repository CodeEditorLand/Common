//! # Debug::DTO::Adapter::DebugAdapterDescriptor: A debug adapter descriptor, one of the three transport shapes

/// A debug adapter descriptor, one of the three transport shapes.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AdapterDebugAdapterDescriptor {
	/// An executable adapter.
	Executable(super::DebugAdapterExecutable::AdapterDebugAdapterExecutable),

	/// A server adapter.
	Server(super::DebugAdapterServer::AdapterDebugAdapterServer),

	/// A named-pipe adapter.
	NamedPipeServer(
		super::DebugAdapterNamedPipeServer::AdapterDebugAdapterNamedPipeServer,
	),
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
