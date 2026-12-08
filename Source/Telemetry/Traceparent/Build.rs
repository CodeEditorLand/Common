//! # Telemetry::Traceparent::Build: build an outgoing header
//!
//! Same trace ID across the whole process; a fresh span ID per call.
//!
//! Implementation detail: `FreshSpanID` is used by `Fn` alone.
//!
//! Exports: `Fn`.

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	time::{SystemTime, UNIX_EPOCH},
};

use super::{Sampled, TraceID, Version};

fn FreshSpanID() -> String {
	let mut H = DefaultHasher::new();

	std::thread::current().id().hash(&mut H);

	match SystemTime::now().duration_since(UNIX_EPOCH) {
		Ok(D) => {
			D.as_nanos().hash(&mut H);
		},

		Err(_) => {},
	}

	format!("{:016x}", H.finish())
}

/// Build a W3C `traceparent` header value for an outgoing crossing.
///
/// Same trace ID across the whole process; fresh span ID per call.
/// Example: `00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01`
pub fn Fn() -> String {
	let TraceID = TraceID::Fn();

	let SpanID = FreshSpanID();

	format!("{}-{}-{}-{}", Version::Const, TraceID, SpanID, Sampled::Const)
}
