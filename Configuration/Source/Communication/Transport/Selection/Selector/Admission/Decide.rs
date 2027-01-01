//! # Transport::Selector::Admission::Decide: decide whether one transport may carry the request

/// Decide whether one transport may carry the request described by
/// `Context`.
pub fn Fn(
	TransportKind: Type::TransportMessageEnum,

	Context: &Context::MessageContextRow,
) -> super::SelectorAdmission {
	if TransportKind == Type::TransportMessageEnum::Unknown {
		return super::SelectorAdmission::Refused("unknown transport kind");
	}

	if !Context.TransportAvailable(TransportKind) {
		return super::SelectorAdmission::Refused(
			"transport is not available in this environment",
		);
	}

	if !Context.IsAllowed(TransportKind) {
		return super::SelectorAdmission::Refused(
			"transport is forbidden by policy",
		);
	}

	let Requirement = Context.Requirement();

	if Requirement.StreamingRequired
		&& TransportKind == Type::TransportMessageEnum::IPC
	{
		return super::SelectorAdmission::Refused(
			"bidirectional streaming is required and IPC is \
			 request/response only",
		);
	}

	if Requirement.CrossProcess
		&& TransportKind == Type::TransportMessageEnum::WASM
	{
		return super::SelectorAdmission::Refused(
			"cross-process is required and WASM runs in the webview realm",
		);
	}

	if Requirement.CrossNetwork
		&& TransportKind == Type::TransportMessageEnum::IPC
	{
		return super::SelectorAdmission::Refused(
			"cross-network is required and IPC is local to the host",
		);
	}

	super::SelectorAdmission::Eligible
}

use crate::Transport::{Context, Type};
