//! # Debug::DTO::Adapter::DebugAdapterDescriptor: A debug adapter descriptor, one of the three transport shapes

/// A debug adapter descriptor, one of the three transport shapes.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Enum {

	/// An executable adapter.
	Executable(super::DebugAdapterExecutable::Struct),

	/// A server adapter.
	Server(super::DebugAdapterServer::Struct),

	/// A named-pipe adapter.
	NamedPipeServer(super::DebugAdapterNamedPipeServer::Struct),
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
