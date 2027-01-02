//! # Telemetry::Schema::Name::IPCSpan: OTel span name for one Mountain IPC invocation outcome

/// OTel span name for one Mountain IPC invocation outcome.
pub fn Fn(Command: &str, Error: bool) -> String {
	match Error {
		true => format!("land:mountain:ipc:{}:error", Command),

		false => format!("land:mountain:ipc:{}", Command),
	}
}
