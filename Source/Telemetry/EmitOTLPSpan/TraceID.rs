//! # Telemetry::EmitOTLPSpan::TraceID: the process-wide trace ID
//!
//! Derived once from the pid and the clock and cached, so every span emitted by
//! this process shares one trace ID.
//!
//! Exports: `Fn` (crate-visible).
//!
//! Implementation detail: `Static` caches the process trace ID used by `Fn`
//! alone.

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};

use super::Now;

static Static:OnceLock<String> = OnceLock::new();

pub(crate) fn Fn() -> &'static str {
	Static.get_or_init(|| {
		let mut H = DefaultHasher::new();

		std::process::id().hash(&mut H);

		Now::Fn().hash(&mut H);

		format!("{:032x}", H.finish() as u128)
	})
}
