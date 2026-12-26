//! # Transport::Selector::Admission::Decide: decide whether one transport may carry the request

/// Decide whether one transport may carry the request described by
/// `Context`.
pub fn Fn(TransportKind:Type::Enum, Context:&Context::Struct) -> super::Enum {

	if TransportKind == Type::Enum::Unknown {
		return super::Enum::Refused("unknown transport kind");
	}

	if !Context.TransportAvailable(TransportKind) {
		return super::Enum::Refused(
			"transport is not available in this environment",
		);
	}

	if !Context.IsAllowed(TransportKind) {
		return super::Enum::Refused("transport is forbidden by policy");
	}

	let Requirement = Context.Requirement();

	if Requirement.StreamingRequired && TransportKind == Type::Enum::IPC {
		return super::Enum::Refused(
			"bidirectional streaming is required and IPC is \
			 request/response only",
		);
	}

	if Requirement.CrossProcess && TransportKind == Type::Enum::WASM {
		return super::Enum::Refused(
			"cross-process is required and WASM runs in the webview realm",
		);
	}

	if Requirement.CrossNetwork && TransportKind == Type::Enum::IPC {
		return super::Enum::Refused(
			"cross-network is required and IPC is local to the host",
		);
	}

	super::Enum::Eligible
}

use crate::Transport::{Context, Type};
